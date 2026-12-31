use super::*;

use super::works::anchor_rows;
use crate::shown::verify::{other_face, OtherRow, OtherView};

impl Win {
    pub(super) fn other_held(&self) -> std::sync::Arc<Option<OtherView>> {
        let grantee = self.shell.settings.role == crate::roles::Role::Grantee;
        self.ux.other_held.get_or((self.shell.moved, grantee), || std::sync::Arc::new(self.seen().other()))
    }

    pub(super) fn others_page(&mut self, ui: &mut egui::Ui, now: f64) {
        let grantee = self.shell.settings.role == crate::roles::Role::Grantee;
        let kind = if grantee { crate::task::Kind::Diligence } else { crate::task::Kind::Book };
        let (mut read, mut forget, mut remember, mut snapshot) = (false, false, false, false);
        let book = self.shell.settings.book.clone();
        let phase = self.phase_of(kind);
        let opt = t(Key::U3Optional);
        let mono = fields::Look { mono: true, ..Default::default() };
        stagger(ui, 1, |ui| {
            let dir_now = if grantee { self.typed.dg_dir.clone() } else { self.typed.rd_dir.clone() };
            let summary = if dir_now.trim().is_empty() { t(Key::Nothing).to_string() } else { width::file_name(&dir_now) };
            let bad = zikaron_glue::doorverbs::is_address(&dir_now).then(|| crate::fetchx::base_of(&dir_now).err()).flatten();
            fields::card(ui, |ui, st| {
                let shape_bad = crate::addressedx::not_address(if grantee { &self.typed.dg_address } else { &self.typed.rd_address }, crate::addressedx::Takes::Address);
                st.field(ui, t(Key::U3AuthorAddress), None, shape_bad.then(|| (t(Key::KitToWhyAddress), true)), |ui, w| {
                    let address = if grantee { &mut self.typed.dg_address } else { &mut self.typed.rd_address };
                    let heads: Vec<String> = book.iter().map(|a| head_tail(a)).collect();
                    let items: Vec<menu::Item> = heads.iter().map(|h| menu::Item::Row(menu::Row { lead: t(Key::Address), label: h, mono: true, ..Default::default() })).collect();
                    let spec = pick::Spec { hint: t(Key::SearchAddress), empty: t(Key::SearchNone), w: PICK_W, dates: None };
                    let keep = |i: usize, q: &str, _: &str, _: &str| matches(q, &[&book[i]]);
                    let inner = |ui: &mut egui::Ui| zikaron_ui::formparts::inner_pick(ui, "others-book", t(Key::U3SeenBeforeDots), false, false, !book.is_empty(), &spec, &items, &keep);
                    let (_, picked) = fields::joined(ui, address, "0x\u{2026}", w, mono, Some(inner));
                    if let Some(i) = picked.flatten() {
                        *address = book[i].clone();
                    }
                });
                zikaron_ui::fields::rows(ui, |ui, f| {
                    let _ = f.fold(ui, "others-more", t(Key::U3MoreOptions), &summary, |ui, f| {
                        f.panel(ui, |ui| {
                            fields::stack(ui, |ui, st| {
                                let said = bad.as_ref().map(|b| (b.human(), true));
                                st.field(ui, t(Key::RecordContent), Some(opt), said, |ui, w| {
                                    let dir = if grantee { &mut self.typed.dg_dir } else { &mut self.typed.rd_dir };
                                    let look = fields::Look { mono: true, bad: bad.is_some(), ..Default::default() };
                                    let (_, pick) = fields::joined(ui, dir, t(Key::BytesWhereHint), w, look, Some(|ui: &mut egui::Ui| fields::inner_key(ui, pick_label(crate::platform::Pick::FileOrFolder), None).clicked()));
                                    if let Some(p) = path_answer(ui.ctx(), egui::Id::new(("zikaron-path-bytes-where", grantee)), pick.unwrap_or(false), crate::platform::Pick::FileOrFolder) {
                                        *dir = p;
                                    }
                                });
                                if grantee {
                                    st.field(ui, t(Key::U4RecordHash), Some(opt), None, |ui, w| fields::line(ui, &mut self.typed.dg_work, "0x\u{2026}", w, mono));
                                    st.field(ui, t(Key::WindowWanted), Some(opt), None, |ui, w| {
                                        let half = ((w - 14.0) / 2.0).max(40.0);
                                        let (row, _) = ui.allocate_exact_size(egui::vec2(w, tk::INPUT_H), egui::Sense::hover());
                                        let left = egui::Rect::from_min_size(row.min, egui::vec2(half, tk::INPUT_H));
                                        let right = egui::Rect::from_min_size(egui::pos2(row.right() - half, row.top()), egui::vec2(half, tk::INPUT_H));
                                        ui.scope_builder(egui::UiBuilder::new().max_rect(left), |ui| fields::line(ui, &mut self.typed.dg_from, t(Key::U4FromSecs), half, mono));
                                        ui.scope_builder(egui::UiBuilder::new().max_rect(right), |ui| fields::line(ui, &mut self.typed.dg_to, t(Key::U4ToSecs), half, mono));
                                    });
                                }
                            });
                        });
                        if grantee {
                            let held = !matches!(crate::action::snapshot_of(&self.shell), crate::action::Snapshot::NotHeld);
                            snapshot = f.go(ui, t(Key::DoSnapshot), "", held, t(Key::SnapshotWholeGoneNext)).clicked();
                        }
                    });
                });
                let address = if grantee { &self.typed.dg_address } else { &self.typed.rd_address };
                let filled = !address.trim().is_empty();
                let known = book.iter().any(|a| a.eq_ignore_ascii_case(address.trim()));
                st.foot(ui, |ui| {
                    let _page = page::Page::new();
                    let shape_bad = crate::addressedx::not_address(address, crate::addressedx::Takes::Address);
                    let why = if shape_bad { t(Key::KitToWhyAddress) } else { t(Key::U3OthersNotRead) };
                    read = key::show(ui, key::Key::new(t(Key::U3ReadIt), Role::Primary).enabled(filled && !shape_bad).why(why).phase(phase)).clicked();
                    if known {
                        forget = key::key(ui, t(Key::U3ForgetAddr), Role::Secondary, true).clicked();
                    } else {
                        remember = key::show(ui, key::Key::new(t(Key::U3RememberAddr), Role::Secondary).enabled(filled).why(t(Key::U3OthersNotRead))).clicked();
                    }
                });
            });
            self.stage_line(ui, kind);
        });
        let address = if grantee { self.typed.dg_address.clone() } else { self.typed.rd_address.clone() };
        if remember {
            self.act(Action::RememberAddress { address: address.clone() }, now);
        }
        if forget {
            self.act(Action::ForgetAddress { address: address.clone() }, now);
        }
        if snapshot {
            self.snapshot_open();
        }
        if grantee {
            self.snapshot_sheet(ui.ctx(), now);
        }
        if read {
            let a = if grantee {
                Action::Diligence { address: self.typed.dg_address.clone(), dir: self.typed.dg_dir.clone(), work: self.typed.dg_work.clone(), from: self.typed.dg_from.clone(), to: self.typed.dg_to.clone() }
            } else {
                Action::ReadBook { address: self.typed.rd_address.clone(), dir: self.typed.rd_dir.clone() }
            };
            self.ux.u3.others_for = Some(format!("{a:?}"));
            self.act(a, now);
        }
        if self.shell.tasks.in_flight(kind) {
            card::card(ui, |ui| states::skeleton_lines(ui, &[0.3, 0.6, 0.5, 0.7]));
            return;
        }
        let input = if grantee {
            Action::Diligence { address: self.typed.dg_address.clone(), dir: self.typed.dg_dir.clone(), work: self.typed.dg_work.clone(), from: self.typed.dg_from.clone(), to: self.typed.dg_to.clone() }
        } else {
            Action::ReadBook { address: self.typed.rd_address.clone(), dir: self.typed.rd_dir.clone() }
        };
        if self.ux.u3.others_for.as_deref().is_some_and(|a| a != format!("{input:?}")) {
            return;
        }
        let held = self.other_held();
        let Some(v) = held.as_ref().as_ref() else {
            return;
        };
        stagger(ui, 2, |ui| {
            ui.horizontal(|ui| {
                if let Some(i) = seg::seg(ui, "others-tabs", &[seg::Cell::from(t(Key::U3Overview)), seg::Cell::from(t(Key::U3EntryByEntry))], self.ux.u3.others_tab) {
                    self.ux.u3.others_tab = i;
                }
            });
        });
        ui.add_space(tk::S4 - ui.spacing().item_spacing.y);
        let key = self.ux.u3.others_tab as u64;
        tab_body(ui, "others", key, |ui| {
            if self.ux.u3.others_tab == 0 {
                if self.others_overview(ui, &v) {
                    self.act(Action::AuditOthers, now);
                }
            } else if let Some(id) = self.others_list(ui, &v) {
                self.push(Route::Other(id), now);
            }
        });
    }

    pub(super) fn snapshot_open(&mut self) {
        if self.typed.dg_snapshot.trim().is_empty() {
            self.typed.dg_snapshot = match self.shell.home.as_ref() {
                Some(h) => h.dir(crate::home::Slot::Kits).display().to_string(),
                None => self.shell.documents.clone(),
            };
        }
        self.ux.snapshot_sheet = true;
    }

    fn snapshot_sheet(&mut self, ctx: &egui::Context, now: f64) {
        if !self.ux.snapshot_sheet {
            return;
        }
        let at = self.typed.dg_snapshot.clone();
        let ready = Self::landing_ok(&at);
        let (mut go, mut close, mut picked) = (false, false, None);
        let out = sheet::show(
            ctx,
            sheet::Spec::new("others-snapshot", tk::SHEET_W),
            self,
            |ui, _me| {
                sheet::title(ui, t(Key::DoSnapshot), "");
                card::form(ui, |ui, f| f.folder(ui, t(Key::SnapshotOut), &at, t(Key::PickNone)));
            },
            |ui, _me| {
                go = key::key(ui, t(Key::DoSnapshot), Role::Primary, ready).clicked();
                close = foot_cancel(ui, true);
                picked = foot_pick(ui, "others-snapshot", crate::platform::Pick::Folder);
            },
        );
        if let Some(p) = picked {
            self.typed.dg_snapshot = p;
        }
        if close || out.esc {
            self.ux.snapshot_sheet = false;
            return;
        }
        if go && ready {
            let who: String = self.typed.dg_address.trim().trim_start_matches("0x").chars().take(10).collect();
            let chosen = crate::home::choose(&crate::home::Kind::File { stem: format!("snapshot-{who}"), ext: "json".into() }, std::path::Path::new(self.typed.dg_snapshot.trim()));
            self.remember_landing(Out::Snapshot, &chosen);
            let a = Action::SaveSnapshot { to: chosen.at.display().to_string() };
            self.act(a, now);
            self.ux.snapshot_sheet = false;
        }
    }

    fn others_overview(&mut self, ui: &mut egui::Ui, v: &OtherView) -> bool {
        let mut audit_go = false;
        let grantee = v.dil.is_some();
        let o = self.seen().overview(v);
        let (glyph, tint) = match o.mark {
            Mark::Ok => (Glyph::Ok, card::Tint::Ok),
            Mark::Todo => (Glyph::Info, card::Tint::Blue),
            _ => (Glyph::Warn, card::Tint::Warn),
        };
        stagger(ui, 3, |ui| {
            card::form(ui, |ui, f| {
                f.summary(ui, glyph, tint, &o.audit, None, &o.sub, |_| ());
                f.facts(ui, &[(t(Key::U3Works), fact_of(&o.works, o.unobtained)), (t(Key::ReaderGrants), fact_of(&o.grants, o.unobtained)), (t(Key::U3LastAnchored), card::Fact::Mono(&o.last))]);
                for (m, said) in &o.sources {
                    let _ = f.row_with(ui, Some(*m), said, "", card::Value::None, |_| ());
                }
                if o.unobtained {
                    f.note(ui, t(Key::ReaderNoContent));
                }
                for (name, why) in &o.missed {
                    let _ = f.info(ui, name, card::Show::Mark(Mark::Warn, why));
                }
            });
        });
        if !o.unobtained {
            stagger(ui, 3, |ui| {
                card::section(ui, t(Key::AuditSection), "", |ui| {
                    card::form(ui, |ui, f| {
                        if super::check::audit_rows(ui, f, &v.state) {
                            audit_go = true;
                        }
                    });
                });
            });
        }
        if let Some((m, said)) = &o.double {
            stagger(ui, 4, |ui| {
                card::section(ui, t(Key::DoubleSale), "", |ui| {
                    card::form(ui, |ui, f| {
                        let _ = f.info(ui, said, card::Show::Mark(*m, ""));
                    });
                });
            });
        }
        if let (false, Some(Done::Book { face, moves, who, .. })) = (grantee, self.shell.book.as_ref()) {
            let key = format!("{who}:{}", moves.len());
            if self.ux.other_hop.0 != key {
                self.ux.other_hop = (key, 0);
            }
            let b = super::persona::other_block(&self.shell, face, moves, self.ux.other_hop.1);
            if let Some(super::persona::Does::Next) = stagger(ui, 4, |ui| super::persona::draw_block(ui, &b)) {
                self.ux.other_hop.1 = (self.ux.other_hop.1 + 1).min(moves.len());
            }
        }
        stagger(ui, 5, |ui| {
            card::section(ui, t(Key::ReaderGrants), "", |ui| {
                card::form(ui, |ui, f| {
                    if o.rows.is_empty() {
                        let _ = f.info(ui, t(Key::U3NoGrants), card::Show::Empty(""));
                        return;
                    }
                    for g in &o.rows {
                        let _ = f.line(ui, None, &g.name, "", false, false, c(C::Ink), |ui| {
                            ui.label(egui::RichText::new(&g.first).font(Type::MonoSmall.font()).color(c(C::Ink3)));
                            ui.label(egui::RichText::new(&g.span).font(Type::Note.font()).color(c(C::Ink2)));
                            if let Some(w) = &g.link {
                                ui.label(egui::RichText::new(w).font(Type::Note.font()).color(c(C::Ink2)));
                            }
                            if let Some(u) = &g.undecided {
                                ui.label(egui::RichText::new(u).font(Type::Note.font()).color(c(C::WarnInk)));
                            }
                        });
                    }
                });
            });
        });
        stagger(ui, 6, |ui| details_card(ui, "others-lineage", &o.details));
        audit_go
    }

    fn others_list(&mut self, ui: &mut egui::Ui, v: &OtherView) -> Option<String> {
        let (listed, generation) = kept(ui.ctx(), self.shell.moved, "others-entries", v.timeline.len(), || {
            others_listed(self.seen().other_rows(v))
        });
        let cols = [table::SEQ, table::TYPE, table::col("", table::Col::Fr(1.0)), table::col("", table::Col::Px(200.0)), table::MARK];
        let hit = stagger(ui, 3, |ui| listed_table(ui, "others-entries", table::Spec::new(&cols, generation).empty(t(Key::OnlyAnchors)), &listed));
        hit
    }

    pub(super) fn other_entry(&mut self, ui: &mut egui::Ui, id: &str, _now: f64) {
        let held = self.other_held();
        let Some(v) = held.as_ref().as_ref() else {
            states::empty(ui, Glyph::Others, t(Key::U3OthersNotRead));
            return;
        };
        let face = self.other_face(id);
        let Some((row, tag, summary, struck)) = face.as_ref().clone() else {
            states::empty(ui, Glyph::Others, t(Key::DetailGone));
            return;
        };
        let anchored = v.seen.as_ref().and_then(|s| s.row(&row.id));
        let pills: Vec<zikaron_ui::card::HeroPill> = anchored.map(|(l, at)| lamp_hero(l, at)).into_iter().collect();
        stagger(ui, 0, |ui| {
            card::hero(ui, &summary, &format!("#{} \u{b7} {}", row.seq, tag), struck, &pills);
        });
        stagger(ui, 1, |ui| {
            card::section(ui, t(Key::BasicInfo), "", |ui| {
                card::form(ui, |ui, f| {
                    if let Some((l, at)) = anchored {
                        anchor_rows(ui, f, &crate::shown::works::anchoring(l, at, at, None));
                    }
                    let _ = f.info(ui, t(Key::V2RecordNo), card::Show::Mono(&format!("#{}", row.seq)));
                });
            });
        });
        stagger(ui, 2, |ui| {
            details_card(
                ui,
                "other-entry-details",
                &[(t(Key::EntryAuthor), Val::mono(v.who.clone())), (t(Key::DetailPick), Val::mono(row.id.clone())), (t(Key::U4RecordFirstAt), Val::figure(anchored.map(|(_, at)| first_anchor_say(at)).unwrap_or_else(|| t(Key::AuditNone).to_string())))],
            )
        });
    }

    pub(super) fn other_title(&self, id: &str) -> String {
        match self.other_face(id).as_ref() {
            Some((r, tag, _, _)) => format!("#{} \u{b7} {tag}", r.seq),
            None => card::short(id),
        }
    }

    pub(super) fn other_face(&self, id: &str) -> std::sync::Arc<Option<(crate::ledgerx::Row, &'static str, String, bool)>> {
        let chain_now = self.shell.chain_now();
        let grantee = self.shell.settings.role == crate::roles::Role::Grantee;
        self.ux.other_face.get_or((self.shell.moved, grantee, id.to_ascii_lowercase()), || {
            let held = self.other_held();
            std::sync::Arc::new(held.as_ref().as_ref().and_then(|v| other_face(v, id, chain_now)))
        })
    }
}

fn others_listed(rows: Vec<OtherRow>) -> Listed {
    rows.into_iter()
        .map(|r| {
            let mut cells = vec![table::Cell::Seq(r.seq), table::Cell::Tag(r.tag.to_string()), table::Cell::Text(r.summary)];
            cells.extend(match r.read {
                Some((lamp, at)) => [table::Cell::Mono(at), table::Cell::Mark(lamp_mark(lamp))],
                None => [table::Cell::Text(String::new()), table::Cell::Text(String::new())],
            });
            (table::Row { cells, click: true, gone: r.struck, on: false }, r.id)
        })
        .collect()
}

pub(super) fn fact_of(s: &str, missing: bool) -> card::Fact<'_> {
    if missing { card::Fact::Quiet(s) } else { card::Fact::Text(s) }
}
