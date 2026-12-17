use super::*;

impl Win {
    fn kit_attaching(&self) -> Vec<String> {
        let mut attach: Vec<String> = match self.ux.u3.kit_orig.as_ref().map(|(_, r)| r) {
            Some(Ok(list)) => list.iter().filter(|o| o.present && !self.ux.u3.kit_orig_off.contains(&o.path)).map(|o| o.path.clone()).collect(),
            _ => Vec::new(),
        };
        for x in self.typed.kit_attach.lines().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()) {
            if !attach.contains(&x) {
                attach.push(x);
            }
        }
        attach
    }

    fn kit_landing_names(&self, with_grants: bool) -> std::collections::BTreeMap<String, String> {
        let attach = self.kit_attaching();
        let wanted: Vec<(String, Result<Vec<String>, String>)> = attach
            .iter()
            .map(|p| (width::file_name(p), match self.shell.vetted.get(p) {
                Some(Ok(d)) => Ok(d.clone()),
                _ => Err(p.clone()),
            }))
            .collect();
        attach.into_iter().zip(crate::kitx::landing_names(&wanted, with_grants, &[])).map(|(p, (n, _))| (p, n)).collect()
    }

    fn kit_pick_key(&self) -> String {
        let home = self.shell.home.as_ref().map(|h| h.root().display().to_string()).unwrap_or_default();
        format!("{home}|{}|{}|{}", self.typed.pick_from.trim(), self.typed.pick_to.trim(), self.typed.pick_ids.trim())
    }

    pub(super) fn kit_page(&mut self, ui: &mut egui::Ui, now: f64) {
        self.takes_drops();
        self.ensure_rows(now);
        let pass = ui.ctx().cumulative_pass_nr();
        if self.ux.u3.kit_drawn_at.is_some_and(|p| pass > p + 1) {
            self.ux.u3.kit_made_for = None;
        }
        self.ux.u3.kit_drawn_at = Some(pass);
        if self.typed.kit_out.trim().is_empty() {
            if let Some(h) = self.shell.home.as_ref() {
                self.typed.kit_out = h.dir(crate::home::Slot::Kits).display().to_string();
            }
        }
        let rows: Vec<crate::ledgerx::Row> = self.shell.rows.as_ref().map(|(r, _)| r.clone()).unwrap_or_default();
        let home_key = self.shell.home.as_ref().map(|h| h.root().display().to_string()).unwrap_or_default();
        let key = format!("{:?}|{}|{}|{}|{}|{}|{}", super::common::spoken(), home_key, self.shell.rows_gen, self.typed.pick_from.trim(), self.typed.pick_to.trim(), self.typed.pick_ids.trim(), rows.len());
        if self.ux.u3.kit_preview.as_ref().map(|(k, _)| k != &key).unwrap_or(true) {
            let parsed = crate::kitx::Pick::parse_ids(&self.typed.pick_from, &self.typed.pick_to, &self.typed.pick_ids);
            let landed: Option<(Result<(Vec<String>, Vec<String>), String>, Result<Vec<crate::kitx::Listed>, String>, Option<crate::kitx::Originals>)> = match (self.shell.home.as_ref(), &parsed) {
                (Some(h), Ok(_)) => {
                    let ask = crate::peekx::Ask::Kit { home: h.root().to_path_buf(), pick: crate::peekx::pick_input(&self.typed.pick_from, &self.typed.pick_to, &self.typed.pick_ids), rows: self.shell.rows_gen };
                    match self.peek(ask, now) {
                        Some(crate::peekx::Got::Kit { preview, originals, admit, withdrawn }) => {
                            self.ux.u3.kit_withdrawn = withdrawn.map(|w| w.into_iter().map(|o| o.name).collect()).unwrap_or_default();
                            Some((preview.map_err(|f| f.human().to_string()), originals.map_err(|f| f.human().to_string()), admit))
                        }
                        _ => None,
                    }
                }
                (_, Err(f)) => Some((Err(f.human().to_string()), Err(f.human().to_string()), None)),
                (None, _) => Some((Err(t(Key::WbNotRead).to_string()), Err(t(Key::WbNotRead).to_string()), None)),
            };
            if let Some((got, orig, admit)) = landed {
                self.ux.u3.kit_orig = Some((key.clone(), orig));
                self.ux.u3.kit_admit = Some((key.clone(), admit));
                self.ux.u3.kit_preview = Some((key.clone(), got));
            }
        }
        let reading = self.ux.u3.kit_preview.as_ref().map(|(k, _)| k != &key).unwrap_or(true);
        let (picked, pick_err) = match self.ux.u3.kit_preview.as_ref().filter(|_| !reading).map(|(_, r)| r) {
            Some(Ok((ids, _))) => (ids.clone(), None),
            Some(Err(e)) => (Vec::new(), Some(e.clone())),
            None => (Vec::new(), None),
        };
        let in_pick: Vec<crate::ledgerx::Row> = rows.iter().filter(|r| picked.iter().any(|i| i.eq_ignore_ascii_case(&r.id))).cloned().collect();
        let mut open_picker = false;
        let mut anchor_now: Vec<(String, bool)> = Vec::new();
        let mut blocked = false;
        let mut got: Vec<String> = if sheet::up(ui.ctx()) { Vec::new() } else { drop::take_dropped(ui.ctx()) };
        let mut clear = false;
        let mut gone: Option<String> = None;
        let phase = self.phase_of(crate::task::Kind::Kit);
        let (mut cancel, mut export_open) = (false, false);
        card::two_cols(ui, tk::SIDE_W, tk::MAIN_MIN_W, |ui, side| match side {
            card::Side::Main => {
                let range = match (self.typed.pick_ids.trim(), self.typed.pick_from.trim(), self.typed.pick_to.trim()) {
                    ("", "", "") => fill1(Key::KitEntriesAll, &in_pick.len().to_string()),
                    ("", a, b) => fill3(Key::KitEntriesRange, a, b, &in_pick.len().to_string()),
                    _ => fill1(Key::KitPickCount, &in_pick.len().to_string()),
                };
                let unread = match self.shell.audit.as_ref() {
                    Some(a) => crate::kitx::unread_chains(&self.shell.basis_chains().iter().map(|(c, _, _)| *c).collect::<Vec<_>>(), &a.report),
                    None => Vec::new(),
                };
                let (unanchored, sendable, on_unread) = crate::kitx::unanchored_where(&in_pick.iter().collect::<Vec<_>>(), &unread);
                stagger(ui, 0, |ui| {
                    card::form(ui, |ui, f| {
                        let (sub, value) = match pick_err.as_ref() {
                            Some(e) => (e.as_str(), ""),
                            None if in_pick.is_empty() => ("", t(Key::U3KitNothingPicked)),
                            None => ("", range.as_str()),
                        };
                        open_picker = f.act_value(ui, t(Key::KitEntries), sub, value, key::Key::new(t(Key::KitPickOpen), Role::Secondary)).clicked();
                        for chain in unread.iter().filter(|c| on_unread.iter().any(|(_, x)| x == *c)) {
                            let n = on_unread.iter().filter(|(_, x)| x == chain).count();
                            let said = fill2(Key::KitOnUnread, &n.to_string(), &super::persona::chain_name(&self.shell, *chain));
                            f.panel(ui, |ui| zikaron_ui::callout::callout(ui, &said));
                        }
                        if !unanchored.is_empty() {
                            let k = key::Key::new(t(Key::U3SendNow), Role::Guide).enabled(!sendable.is_empty());
                            let said = fill1(Key::KitUnanchored, &unanchored.len().to_string());
                            f.panel(ui, |ui| zikaron_ui::callout::callout(ui, &said));
                            if f.keys(ui, |ui| key::show(ui, k).clicked()) {
                                anchor_now = sendable.clone();
                            }
                        }
                    });
                });
                stagger(ui, 1, |ui| {
                    let orig = self.ux.u3.kit_orig.as_ref().map(|(_, r)| r.clone());
                    let admit = self.ux.u3.kit_admit.as_ref().and_then(|(_, a)| a.clone());
                    let landing = self.kit_landing_names(in_pick.iter().any(|r| r.kind == zikaron_glue::book::Kind::Grant));
                    card::section(ui, t(Key::KitOriginalsLabel), "", |ui| {
                        card::form(ui, |ui, f| {
                            f.keep(ui);
                            match orig {
                                Some(Ok(list)) if !list.is_empty() => {
                                    let mut removed = 0usize;
                                    for one in &list {
                                        if self.ux.u3.kit_orig_off.contains(&one.path) {
                                            removed += 1;
                                            continue;
                                        }
                                        let changed = matches!((self.shell.vetted.get(&one.path), admit.as_ref()), (Some(Ok(d)), Some(a)) if !a.admits_any_hex(d));
                                        let sub = if !one.present {
                                            t(Key::KitOriginalGone)
                                        } else if changed {
                                            t(Key::KitNotAnOriginalRow)
                                        } else {
                                            ""
                                        };
                                        f.key(("kit-orig", one.id.to_ascii_lowercase(), one.path.as_str()));
                                        let name = landing.get(&one.path).unwrap_or(&one.name);
                                        let (_, hit) = f.line(ui, Some(card::Lead::Glyph(Glyph::File)), name, sub, false, false, c(C::Ink), |ui| {
                                            let hit = key::show_w(ui, key::Key::new(t(Key::KitRemove), Role::Secondary), ROW_KEY_W).clicked();
                                            ui.label(egui::RichText::new(format!("#{}", one.seq)).font(Type::MonoSmall.font()).color(c(C::Ink2)));
                                            hit
                                        });
                                        if hit {
                                            self.ux.u3.kit_orig_off.insert(one.path.clone());
                                        }
                                    }
                                    if removed > 0 {
                                        f.key("kit-orig-back");
                                        if f.act(ui, &fill1(Key::KitOriginalsRemoved, &removed.to_string()), "", key::Key::new(t(Key::KitOriginalsPutBack), Role::Secondary)).clicked() {
                                            self.ux.u3.kit_orig_off.clear();
                                        }
                                    }
                                }
                                Some(Err(e)) => {
                                    let _ = f.line(ui, Some(card::Lead::Mark(Mark::Bad)), &e, "", false, false, c(C::BadInk), |_| ());
                                }
                                _ if !self.ux.u3.kit_withdrawn.is_empty() => {}
                                _ => {
                                    let _ = f.line(ui, None, t(Key::Nothing), "", false, false, c(C::Ink3), |_| ());
                                }
                            }
                            for name in self.ux.u3.kit_withdrawn.clone() {
                                let _ = f.line(ui, Some(card::Lead::Glyph(Glyph::File)), &name, t(Key::KitWithdrawnRow), false, false, c(C::Ink3), |_| ());
                            }
                        })
                    });
                });
                stagger(ui, 2, |ui| {
                    let lines_in: Vec<String> = self.typed.kit_attach.lines().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
                    let listed: Vec<String> = match self.ux.u3.kit_orig.as_ref().map(|(_, r)| r) {
                        Some(Ok(list)) => list.iter().filter(|o| o.present).map(|o| o.path.clone()).collect(),
                        _ => Vec::new(),
                    };
                    let pending: Vec<String> = lines_in.iter().chain(listed.iter()).filter(|x| !self.shell.vetted.contains_key(*x)).cloned().collect();
                    if !pending.is_empty() && !self.shell.tasks.in_flight(crate::task::Kind::Vet) {
                        self.auto(Action::VetAttachments { paths: pending }, now);
                    }
                    let names_key = format!("{:?}|{}", super::common::spoken(), self.typed.kit_attach);
                    let landed = if !lines_in.is_empty() && self.ux.u3.kit_names.as_ref().map(|(k, _)| k != &names_key).unwrap_or(true) {
                        match self.peek(crate::peekx::Ask::Names { paths: lines_in.clone() }, now) {
                            Some(crate::peekx::Got::Names(v)) => Some(v),
                            _ => None,
                        }
                    } else {
                        None
                    };
                    if let Some(read) = landed {
                        let names: Vec<(String, Result<Option<(String, bool)>, String>)> = read
                            .into_iter()
                            .map(|(x, got)| match got {
                                Ok(v) if v.iter().any(|(_, n)| n.is_none()) => (x.clone(), Ok(None)),
                                Ok(v) => {
                                    let folder = v.is_empty() || v.iter().any(|(o, _)| o.contains('/'));
                                    let renamed = v.iter().any(|(o, n)| n.as_deref() != Some(o.as_str()));
                                    let base = width::file_name(&x);
                                    let said = if folder { format!("{}/ \u{b7} {}", crate::kitx::kit_segment(&base).unwrap_or(base.clone()), v.len()) } else { v.first().and_then(|(_, n)| n.clone()).unwrap_or_default() };
                                    (x.clone(), Ok(Some((said, renamed))))
                                }
                                Err(f) => (x.clone(), Err(f.human().to_string())),
                            })
                            .collect();
                        self.ux.u3.kit_names = Some((names_key, names));
                    }
                    let admit = self.ux.u3.kit_admit.as_ref().and_then(|(_, a)| a.clone());
                    let landing = self.kit_landing_names(in_pick.iter().any(|r| r.kind == zikaron_glue::book::Kind::Grant));
                    let names = if lines_in.is_empty() { Vec::new() } else { self.ux.u3.kit_names.as_ref().map(|(_, r)| r.clone()).unwrap_or_default() };
                    let mut add = false;
                    let title = format!("{} \u{b7} {}", t(Key::KitAttach), t(Key::U3Optional));
                    card::section(ui, &title, "", |ui| {
                        card::form(ui, |ui, f| {
                            f.keep(ui);
                            for (path, named) in &names {
                                let sub = match (self.shell.vetted.get(path), named) {
                                    (None, _) => t(Key::KitVetting).to_string(),
                                    (Some(Err(e)), _) => e.human().to_string(),
                                    (Some(Ok(d)), _) if admit.as_ref().map(|a| !a.admits_any_hex(d)).unwrap_or(false) => t(Key::KitNotAnOriginalRow).to_string(),
                                    (Some(Ok(_)), Ok(Some((n, _)))) => fill1(Key::KitExportAs, &match landing.get(path).filter(|l| **l != width::file_name(path)).and_then(|l| crate::kitx::kit_segment(l)) {
                                        Some(seg) => match n.split_once("/ \u{b7} ") {
                                            Some((_, count)) => format!("{seg}/ \u{b7} {count}"),
                                            None => seg,
                                        },
                                        None => n.clone(),
                                    }),
                                    (Some(Ok(_)), Ok(None)) => {
                                        blocked = true;
                                        t(Key::KitNameRefused).to_string()
                                    }
                                    (Some(Ok(_)), Err(e)) => e.clone(),
                                };
                                f.key(("kit-attach", path.as_str()));
                                let (_, hit) = f.line(ui, Some(card::Lead::Glyph(Glyph::File)), &width::file_name(path), &sub, false, false, c(C::Ink), |ui| key::show_w(ui, key::Key::new(t(Key::KitRemove), Role::Secondary), ROW_KEY_W).clicked());
                                if hit {
                                    gone = Some(path.clone());
                                }
                            }
                            f.key("kit-attach-add");
                            add = f.add_row(ui, t(Key::ReadNetAdd)).clicked();
                            if lines_in.len() > 1 {
                                f.key("kit-attach-clear");
                                clear = f.act(ui, t(Key::U3AttachClear), "", key::Key::new(t(Key::PickClear), Role::Secondary)).clicked();
                            }
                        });
                    });
                    got.extend(path_answer(ui.ctx(), egui::Id::new("zikaron-path-kit-attach"), add, crate::platform::Pick::FileOrFolder));
                    if clear {
                        for x in &lines_in {
                            self.shell.vetted.remove(x);
                        }
                    }
                });
                stagger(ui, 3, |ui| {
                    fields::card(ui, |ui, st| {
                        st.field(ui, t(Key::KitNoteLabel), None, None, |ui, _| input::area_words(ui, &mut self.typed.kit_note, 2, ""));
                    });
                });
                stagger(ui, 4, |ui| {
                    card::form(ui, |ui, f| {
                        let sealed = self.ux.u3.kit_addressed;
                        if f.switch(ui, t(Key::KitAsFolder), "", self.ux.u3.kit_folder && !sealed, !sealed) {
                            self.ux.u3.kit_folder = !self.ux.u3.kit_folder;
                        }
                        if f.switch(ui, t(Key::KitAddressed), "", sealed, true) {
                            self.ux.u3.kit_addressed = !sealed;
                        }
                        let old = self.shell.rows.as_ref().is_some_and(|(r, _)| r.iter().any(|x| x.law == zikaron_glue::book::Law::One));
                        let with = self.ux.u3.kit_companion.unwrap_or(crate::action::COMPANION_BY_DEFAULT);
                        if old && f.switch(ui, t(Key::KitCompanion), "", with, true) {
                            self.ux.u3.kit_companion = Some(!with);
                        }
                    });
                });
                let ready = !reading && !in_pick.is_empty() && !blocked;
                stagger(ui, 5, |ui| {
                    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), tk::KEY_H), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = tk::S2;
                        let why = t(if reading { Key::PeekReading } else if in_pick.is_empty() { Key::U3KitNothingPicked } else { Key::KitNameRefused });
                        export_open = key::show(ui, key::Key::new(t(Key::U3KitKey), Role::Primary).enabled(ready).phase(phase).why(why)).clicked();
                        cancel = key::key(ui, t(Key::CfBack), Role::Secondary, true).clicked();
                    });
                    self.stage_line(ui, crate::task::Kind::Kit);
                    let made_here = self.ux.u3.kit_made_for.as_deref() == Some(self.kit_pick_key().as_str());
                    if let (Some(Done::Kit { entries, files, left_out, unreadable, withdrawn, .. }), true) = (self.shell.kit.clone(), made_here) {
                        motion::stagger(ui, egui::Id::new("kit-made"), 1, 0, |ui| {
                            states::banner(ui, states::Banner::Ok, &fill2(Key::KitMadeBanner, &entries.to_string(), &files.to_string()), |_| ());
                        });
                        for p in &withdrawn {
                            hint(ui, &format!("{} \u{b7} {}", width::file_name(p), t(Key::KitWithdrawnRow)));
                        }
                        for p in &left_out {
                            hint(ui, &format!("{} \u{b7} {}", width::file_name(p), t(Key::KitNotAnOriginalRow)));
                        }
                        for (p, f) in &unreadable {
                            hint(ui, &format!("{} \u{b7} {}", width::file_name(p), f.human()));
                        }
                    }
                });
            }
            card::Side::Side => {
                stagger(ui, 6, |ui| self.kits_index(ui));
            }
        });
        if let Some(g) = gone {
            self.shell.vetted.remove(&g);
            self.typed.kit_attach = self.typed.kit_attach.lines().filter(|x| x.trim() != g).collect::<Vec<_>>().join("\n");
        }
        if clear {
            self.typed.kit_attach.clear();
        }
        for p in got {
            self.shell.vetted.remove(p.trim());
            if !self.typed.kit_attach.is_empty() && !self.typed.kit_attach.ends_with('\n') {
                self.typed.kit_attach.push('\n');
            }
            self.typed.kit_attach.push_str(&p);
        }
        if export_open {
            kit_sheet_set(ui.ctx(), Some(KitSheet::Export { waiting: false, sealed: false }));
        }
        if cancel {
            self.back(now);
        }
        let ready = !reading && !in_pick.is_empty() && !blocked;
        let export = self.kit_sheets(ui.ctx(), in_pick.len(), ready);
        if !anchor_now.is_empty() {
            for (id, fresh) in &anchor_now {
                if *fresh {
                    self.act(Action::QueueEntry { id: id.clone() }, now);
                }
            }
            let pos = self
                .shell
                .queue
                .items
                .iter()
                .filter(|q| !q.step.in_flight())
                .enumerate()
                .filter(|(_, q)| anchor_now.iter().any(|(id, _)| *id == q.id))
                .map(|(i, _)| i + 1)
                .max();
            if let Some(count) = pos {
                self.u3_open_confirm(U3Confirm::Send { count });
            }
        }
        if open_picker {
            self.ux.u3.kit_pick = Some(KitPick { ids: picked.iter().map(|x| x.to_ascii_lowercase()).collect() });
        }
        if export {
            let pick = crate::kitx::Pick::parse_ids(&self.typed.pick_from, &self.typed.pick_to, &self.typed.pick_ids).unwrap_or_default();
            let sealed = self.ux.u3.kit_addressed;
            let stem = if sealed { zikaron_glue::addressed::DEFAULT_STEM.to_string() } else { crate::kitx::landing_stem(&rows, &pick) };
            let folder = self.ux.u3.kit_folder && !sealed;
            let kind = if folder {
                crate::home::Kind::Bundle { stem: stem.clone() }
            } else {
                crate::home::Kind::File { stem: stem.clone(), ext: zikaron_glue::container::EXT_KIT.to_string() }
            };
            let chosen = crate::home::choose(&kind, std::path::Path::new(self.typed.kit_out.trim()));
            self.remember_landing(Out::Kit, &chosen);
            let out = chosen.at.display().to_string();
            let attach = self.kit_attaching();
            let a = Action::ExportKit {
                from: self.typed.pick_from.clone(),
                to: self.typed.pick_to.clone(),
                ids: self.typed.pick_ids.clone(),
                attach: attach.join("\n"),
                note: self.typed.kit_note.clone(),
                out,
                form: if folder { zikaron_glue::pack::Form::Folder } else { zikaron_glue::pack::Form::File }.word().to_string(),
                recipient: if sealed { self.typed.kit_to.trim().to_string() } else { String::new() },
                recipient_key: if sealed { self.typed.kit_to_key.trim().to_string() } else { String::new() },
                originals: crate::kitx::ORIGINALS_LISTED.to_string(),
                companion: self.ux.u3.kit_companion.unwrap_or(crate::action::COMPANION_BY_DEFAULT), since: String::new(), until: String::new(), leave_out: Vec::new(),
            };
            self.shell.kit = None;
            self.ux.u3.kit_made_for = Some(self.kit_pick_key());
            let started = matches!(self.act(a, now), Applied::Started(crate::task::Kind::Kit));
            kit_sheet_set(ui.ctx(), started.then_some(KitSheet::Export { waiting: true, sealed }));
        }
    }

    fn kits_index(&mut self, ui: &mut egui::Ui) {
        let rows = self.shell.kits_index.clone();
        let mine: Vec<crate::kitsindex::Row> = self.shell.kits_here().unwrap_or_default();
        let mut open: Option<String> = None;
        card::section(ui, t(Key::KitsLocal), "", |ui| {
            card::form(ui, |ui, f| {
                if mine.is_empty() {
                    let none = if rows.is_none() || self.shell.kits_root.is_none() { t(Key::WbNotRead) } else { t(Key::KitsNone) };
                    let _ = f.line(ui, None, none, "", false, false, c(C::Ink3), |_| ());
                }
                for r in mine.iter().rev() {
                    if f.go_sub(ui, &width::file_name(&r.path), &crate::when::day(r.created)).clicked() {
                        open = Some(r.path.clone());
                    }
                }
            });
        });
        if let Some(p) = open {
            self.ux.u3.drop_armed = None;
            kit_sheet_set(ui.ctx(), Some(KitSheet::Local(p)));
        }
    }

    fn kit_sheets(&mut self, ctx: &egui::Context, entries: usize, ready: bool) -> bool {
        let Some(open) = kit_sheet_get(ctx) else { return false };
        if self.any_sheet() {
            kit_sheet_set(ctx, None);
            return false;
        }
        match open {
            KitSheet::Export { waiting, sealed } => {
                let running = self.shell.tasks.in_flight(crate::task::Kind::Kit);
                let phase = self.phase_of(crate::task::Kind::Kit);
                if waiting && !running && !(sealed && matches!(phase, Phase::Done { .. })) {
                    kit_sheet_set(ctx, None);
                    return false;
                }
                let at = self.typed.kit_out.clone();
                let addressed = if waiting { sealed } else { self.ux.u3.kit_addressed };
                let (to, to_key) = (self.typed.kit_to.trim().to_string(), self.typed.kit_to_key.trim().to_string());
                let to_bad = crate::addressedx::not_address(&to, crate::addressedx::Takes::Address);
                let key_bad = !to_key.is_empty() && crate::addressedx::key_of(&to_key).is_none();
                let recipient_ok = !addressed || (to.is_empty() != to_key.is_empty() && !to_bad && !key_bad);
                let ready = ready && Self::landing_ok(&at) && recipient_ok;
                let why = if recipient_ok { "" } else if to_bad { t(Key::KitToWhyAddress) } else if key_bad { t(Key::KitToWhyKey) } else { t(Key::KitToWhy) };
                let (mut go, mut close, mut picked) = (false, false, None);
                let out = sheet::show(
                    ctx,
                    sheet::Spec::new("kit-export", tk::SHEET_W),
                    self,
                    |ui, me| {
                        sheet::title(ui, t(Key::U3UseForKit), "");
                        card::form(ui, |ui, f| {
                            let _ = f.info(ui, t(Key::LedgerEntries), card::Show::Text(&fill1(Key::U3EntriesCount, &entries.to_string())));
                            f.folder(ui, t(Key::IdStore), &at, t(Key::PickNone));
                        });
                        if addressed {
                            fields::stack(ui, |ui, st| {
                                st.field(ui, t(Key::KitToAddress), None, to_bad.then(|| (t(Key::KitToWhyAddress), true)), |ui, w| {
                                    fields::off(ui, !to_key.is_empty(), |ui| fields::line(ui, &mut me.typed.kit_to, "0x", w, fields::Look { mono: true, bad: to_bad, ..Default::default() }))
                                });
                                st.field(ui, t(Key::KitToKey), None, key_bad.then(|| (t(Key::KitToWhyKey), true)), |ui, w| {
                                    fields::off(ui, !to.is_empty(), |ui| fields::line(ui, &mut me.typed.kit_to_key, "0x", w, fields::Look { mono: true, bad: key_bad, ..Default::default() }))
                                });
                            });
                        }
                        me.stage_line(ui, crate::task::Kind::Kit);
                    },
                    |ui, _me| {
                        go = key::show(ui, key::Key::new(t(Key::IdExportGroup), Role::Primary).enabled(ready).phase(phase).why(why)).clicked();
                        close = key::key(ui, t(Key::CfBack), Role::Secondary, true).clicked();
                        picked = foot_pick(ui, "kit-out", crate::platform::Pick::Folder);
                    },
                );
                if let Some(p) = picked {
                    self.typed.kit_out = p;
                }
                if close || out.esc {
                    kit_sheet_set(ctx, None);
                    return false;
                }
                go && ready && !running
            }
            KitSheet::Local(path) => {
                let Some(r) = self.shell.kits_index.as_ref().and_then(|rows| rows.iter().find(|r| r.path == path).cloned()) else {
                    kit_sheet_set(ctx, None);
                    return false;
                };
                let at = match self.ux.u3.link_typed.iter().position(|(k, _, _)| *k == r.path) {
                    Some(i) => i,
                    None => {
                        self.ux.u3.link_typed.push((r.path.clone(), String::new(), false));
                        self.ux.u3.link_typed.len() - 1
                    }
                };
                if !self.ux.u3.link_typed[at].2 {
                    self.ux.u3.link_typed[at].1 = r.link.clone().unwrap_or_default();
                }
                let armed = self.ux.u3.drop_armed.as_deref() == Some(r.path.as_str());
                let (mut save_link, mut drop_copy, mut close) = (None, false, false);
                let out = sheet::show(
                    ctx,
                    sheet::Spec::new("kit-local", tk::SHEET_W),
                    self,
                    |ui, me| {
                        sheet::title(ui, &width::file_name(&r.path), "");
                        details_list(ui, "kit-local", &[(t(Key::U3KitOut), Val::mono(r.path.clone())), (t(Key::KitId), Val::mono(r.id.clone()))]);
                        fields::stack(ui, |ui, st| {
                            st.field(ui, t(Key::KitLink), Some(t(Key::U3Optional)), None, |ui, w| {
                                let look = fields::Look { mono: true, ..Default::default() };
                                let (resp, save) = fields::joined(ui, &mut me.ux.u3.link_typed[at].1, t(Key::KitLinkHint), w, look, Some(|ui: &mut egui::Ui| fields::inner_key(ui, t(Key::DoSaveLink), None).clicked()));
                                if resp.changed() {
                                    me.ux.u3.link_typed[at].2 = true;
                                }
                                if save == Some(true) {
                                    save_link = Some(me.ux.u3.link_typed[at].1.clone());
                                }
                            });
                        });
                    },
                    |ui, me| {
                        close = page::Page::new().primary(ui, t(Key::ToastClose)).1.clicked();
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            if armed {
                                if key::key(ui, t(Key::DropCopyConfirm), Role::Danger, true).clicked() {
                                    drop_copy = true;
                                }
                            } else if key::key(ui, t(Key::DoDropCopy), Role::Secondary, true).clicked() {
                                me.ux.u3.drop_armed = Some(r.path.clone());
                            }
                        });
                    },
                );
                if close || out.esc {
                    self.ux.u3.drop_armed = None;
                    kit_sheet_set(ctx, None);
                }
                let now = self.ux.now;
                if let Some(link) = save_link {
                    if let Applied::KitLinked { .. } = self.act(Action::SetKitLink { path: r.path.clone(), link }, now) {
                        self.ux.u3.link_typed.retain(|(k, _, _)| *k != r.path);
                    }
                }
                if drop_copy {
                    self.act(Action::DropKitCopy { path: r.path.clone() }, now);
                    self.ux.u3.drop_armed = None;
                    kit_sheet_set(ctx, None);
                }
                false
            }
        }
    }

    pub(super) fn kit_pick_sheet(&mut self, ctx: &egui::Context) {
        let chain_now = self.shell.chain_now();
        if self.ux.u3.kit_pick.is_none() {
            return;
        }
        let rows: Vec<crate::ledgerx::Row> = self.shell.rows.as_ref().map(|(r, _)| r.clone()).unwrap_or_default();
        let reading = crate::retractx::read(&rows);
        let mut done = false;
        let mut close = false;
        let typed = std::cell::RefCell::new((self.ux.search.get("kit-pick").cloned().unwrap_or_default(), self.ux.range.get("kit-pick").cloned().unwrap_or_default()));
        let today = (self.shell.clock)();
        let keep = |row: &crate::ledgerx::Row, query: &str, range: &(String, String)| {
            let (tag, summary, _) = row_face(&rows, &reading, row, chain_now);
            matches(query, &[&format!("#{}", row.seq), tag, &summary, &row.id]) && crate::kitx::in_days(row.anchored_at, &range.0, &range.1)
        };
        let out = sheet::show(
            ctx,
            sheet::Spec::new("kit-pick", tk::SHEET_WIDE),
            self,
            |ui, me| {
                sheet::title(ui, t(Key::KitPickTitle), "");
                {
                    let (query, range) = &mut *typed.borrow_mut();
                    search_row(ui, "kit-pick", query, t(Key::SearchLedger), range, today);
                }
                let (query, range) = typed.borrow().clone();
                let n = me.ux.u3.kit_pick.as_ref().map(|s| s.ids.len()).unwrap_or(0);
                let (mut all, mut none) = (false, false);
                let mut flip: Option<String> = None;
                let picked: Vec<String> = me.ux.u3.kit_pick.as_ref().map(|s| s.ids.clone()).unwrap_or_default();
                zikaron_ui::scroll::nested(ui, egui::ScrollArea::vertical().id_salt("kit-pick-list").max_height(PICK_LIST_H), |ui| {
                    card::form(ui, |ui, f| {
                        let _ = f.line(ui, None, &fill1(Key::KitPickCount, &n.to_string()), "", false, false, c(C::Ink), |ui| {
                            let (k_none, k_all) = (key::Key::new(t(Key::KitPickNone), Role::Secondary).enabled(n > 0), key::Key::new(t(Key::U3FilterAll), Role::Secondary));
                            let w = key::size_of(ui, &k_none).x.max(key::size_of(ui, &k_all).x).max(ROW_KEY_W);
                            none = key::show_w(ui, k_none, w).clicked();
                            all = key::show_w(ui, k_all, w).clicked();
                        });
                        for row in rows.iter().filter(|r| keep(r, &query, &range)) {
                            let (tag, summary, struck) = row_face(&rows, &reading, row, chain_now);
                            let on = picked.iter().any(|x| x.eq_ignore_ascii_case(&row.id));
                            let mut switched = false;
                            let (resp, _) = f.line(ui, None, "", "", false, false, c(C::Ink), |ui| {
                                switched = toggle::switch(ui, on, true).clicked();
                                mark::tag(ui, tag);
                                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = PICK_SEQ_GAP;
                                    paint::text(ui, &format!("#{}", row.seq), Type::MonoSmall, c(C::Ink3));
                                    let room = (ui.available_width() - PICK_SEQ_GAP).max(0.0);
                                    let r = paint::line(ui, &summary, Type::Body, if struck { c(C::Ink3) } else { c(C::Ink) }, room);
                                    if struck {
                                        ui.painter().hline(r.rect.x_range(), r.rect.center().y, egui::Stroke::new(1.0_f32, c(C::Ink3)));
                                    }
                                });
                            });
                            let row_click = ui.interact(resp.rect, pick_row_id(row), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
                            if switched || row_click {
                                flip = Some(row.id.clone());
                            }
                        }
                    });
                });
                if all {
                    me.ux.u3.kit_pick = Some(KitPick { ids: rows.iter().filter(|r| keep(r, &query, &range)).map(|r| r.id.to_ascii_lowercase()).collect() });
                }
                if none {
                    me.ux.u3.kit_pick = Some(KitPick { ids: Vec::new() });
                }
                if let (Some(id), Some(st)) = (flip, me.ux.u3.kit_pick.as_mut()) {
                    if st.ids.iter().any(|x| x.eq_ignore_ascii_case(&id)) {
                        st.ids.retain(|x| !x.eq_ignore_ascii_case(&id));
                    } else {
                        st.ids.push(id.to_ascii_lowercase());
                    }
                }
            },
            |ui, _me| {
                if page::Page::new().primary(ui, t(Key::KitPickDone)).1.clicked() {
                    done = true;
                }
                if key::key(ui, t(Key::CfBack), Role::Secondary, true).clicked() {
                    close = true;
                }
            },
        );
        let (query, range) = typed.into_inner();
        self.ux.search.insert("kit-pick", query);
        self.ux.range.insert("kit-pick", range);
        if out.esc {
            close = true;
        }
        if done {
            if let Some(st) = self.ux.u3.kit_pick.take() {
                self.typed.pick_ids = st.ids.join(",");
                self.typed.pick_from.clear();
                self.typed.pick_to.clear();
            }
        } else if close {
            self.ux.u3.kit_pick = None;
        }
    }
}

const ROW_KEY_W: f32 = 92.0;

const PICK_LIST_H: f32 = 300.0;
const PICK_SEQ_GAP: f32 = 8.0;

#[derive(Clone, Debug, PartialEq, Eq)]
enum KitSheet {
    Export { waiting: bool, sealed: bool },
    Local(String),
}

fn kit_sheet_id() -> egui::Id {
    egui::Id::new("zikaron-kit-sheet")
}

fn kit_sheet_get(ctx: &egui::Context) -> Option<KitSheet> {
    let pass = zikaron_ui::motion::pass(ctx);
    let kept = ctx.data(|d| d.get_temp::<Option<(KitSheet, u64)>>(kit_sheet_id())).flatten();
    let now = kept.filter(|(_, at)| at + 1 >= pass).map(|(s, _)| s);
    kit_sheet_set(ctx, now.clone());
    now
}

fn kit_sheet_set(ctx: &egui::Context, s: Option<KitSheet>) {
    let pass = zikaron_ui::motion::pass(ctx);
    ctx.data_mut(|d| d.insert_temp(kit_sheet_id(), s.map(|s| (s, pass))));
}

pub(super) fn kit_export_up(ctx: &egui::Context, up: bool) {
    kit_sheet_set(ctx, up.then_some(KitSheet::Export { waiting: false, sealed: false }));
}

fn pick_row_id(row: &crate::ledgerx::Row) -> egui::Id {
    egui::Id::new(("kit-pick-row", row.id.to_ascii_lowercase()))
}

#[cfg(test)]
mod pick_tests {
    use zikaron_glue::book::Law;

    #[test]
    fn each_row_of_the_pick_table_is_its_own_control_in_a_ledger_in_two_segments() {
        let row = super::super::others::two_law_tests::row;
        let (old, new) = (row(Law::One, 1, "0xAA01"), row(Law::Two, 1, "0xbb01"));
        assert_ne!(super::pick_row_id(&old), super::pick_row_id(&new), "two rows numbered #1, one in each segment, are two controls");
        assert_eq!(super::pick_row_id(&old), super::pick_row_id(&row(Law::One, 7, "0xaa01")), "a row is known by its entry id, whatever its number");
    }
}
