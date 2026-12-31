use super::*;
use crate::shown::grants::{self as shown, GRANT_LASTS, GRANT_START, custom_of, custom_start, custom_window, days_say, lasts_from, lasts_to, span_of, span_say, work_why, ymd, Judged, OnChain};
use zikaron_ui::lasts;
use zikaron_ui::formparts;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum OutSheet {
    GrantFile(String),
    Badge(String),
    Upstream(String),
}

pub(super) fn span_trail(ui: &mut egui::Ui, w: Option<(u64, u64)>) {
    ui.label(egui::RichText::new(span_say(w)).font(Type::Note.font()).color(c(C::Ink2)));
}

pub(super) fn span_trail_days(ui: &mut egui::Ui, w: Option<(u64, u64)>) {
    let font = Type::Note.font();
    if let Some((a, b)) = w {
        ui.label(egui::RichText::new(days_say(a, b)).font(font.clone()).color(c(C::Ink3)));
    }
    ui.label(egui::RichText::new(span_say(w)).font(font).color(c(C::Ink2)));
}

const GRANT_NO_W: f32 = 120.0;

fn folder_row(f: &mut card::Form, ui: &mut egui::Ui, label: &str, path: &str) {
    let label_w = paint::galley(ui, label, Type::Body, c(C::Ink)).size().x;
    let _ = f.line(ui, Some(card::Lead::Glyph(Glyph::Folder)), label, "", false, false, c(C::Ink), |ui| {
        if path.trim().is_empty() {
            ui.label(egui::RichText::new(t(Key::PickNone)).font(Type::Note.font()).color(c(C::Ink3)));
        } else {
            let font = Type::MonoSmall.font();
            let room = (ui.available_width() - label_w - tk::S5).max(40.0);
            let shown = width::elide_mid(ui, path, font.clone(), room);
            let r = ui.label(egui::RichText::new(&shown).font(font).color(c(C::Ink)));
            if shown != path {
                let _ = zikaron_ui::layer::tip(r, path);
            }
        }
    });
}

fn standing(ui: &mut egui::Ui, m: Mark, s: Option<&str>) {
    let Some(s) = s.filter(|s| !s.is_empty()) else { return };
    let kind = match m {
        Mark::Bad => states::Banner::Bad,
        Mark::Warn => states::Banner::Warn,
        Mark::Ok => states::Banner::Ok,
        _ => states::Banner::Note,
    };
    states::banner(ui, kind, s, |_| ());
}

impl Win {
    pub(super) fn grants_list(&mut self, ui: &mut egui::Ui, now: f64) {
        self.ensure_rows(now);
        self.ensure_grants(now);
        let chain_now = self.chain_now();
        let mut query = self.ux.search.get("grants").cloned().unwrap_or_default();
        let mut range = self.ux.range.get("grants").cloned().unwrap_or_default();
        let today = (self.shell.clock)();
        stagger(ui, 0, |ui| search_row(ui, "grants", &mut query, t(Key::SearchGrants), &mut range, today));
        let (view, generation) = kept(ui.ctx(), self.shell.moved, "grants", (&query, &range, chain_now), || {
            grants_listed(self.seen().grants(&query, &range))
        });
        let (empty, listed, migratable) = (view.0, &view.1, view.2);
        let mut open: Option<String> = None;
        let mut migrate = false;
        if migratable > 0 {
            stagger(ui, 1, |ui| {
                card::form(ui, |ui, f| {
                    migrate = f.go(ui, t(Key::MigrateTitle), &fill1(Key::MigrateGo, &migratable.to_string()), true, "").clicked();
                });
            });
        }
        if migrate {
            self.act(Action::MigrateGrants, now);
        }
        stagger(ui, 1, |ui| {
            let cols = [
                table::col(t(Key::U3Work), table::Col::Fr(1.0)),
                table::col(t(Key::U3Window), table::Col::Auto { min: 120.0, max: 320.0 }),
                table::col(t(Key::GrantNo), table::Col::Px(GRANT_NO_W)),
                table::col(t(Key::U3State), table::Col::Px(84.0)),
                table::MARK,
            ];
            open = listed_table(ui, "grants", table::Spec::new(&cols, generation).head(true).empty(empty), listed);
        });
        self.ux.search.insert("grants", query);
        self.ux.range.insert("grants", range);
        if let Some(id) = open {
            self.push(Route::Grant(id), now);
        }
    }

    pub(super) fn grant_detail(&mut self, ui: &mut egui::Ui, row: &crate::ledgerx::Row, now: f64) {
        self.ensure_grants(now);
        let ready = self.opened.as_ref().is_some_and(|d| d.id == row.id);
        let d = self.seen().grant(row);
        let mut go_other = false;
        let at = self.seen().remembered_at();
        let export_phase = self.phase_of(crate::task::Kind::Gate);
        let (mut copied, mut copy, mut export, mut story, mut send, mut revoke) = (None, false, false, false, false, false);
        let pills: Vec<card::HeroPill> = d.pills.iter().cloned().map(|(words, tone, live)| card::HeroPill { words, tone, live }).collect();
        stagger(ui, 0, |ui| {
            card::hero(ui, &d.record, &d.sub, false, &pills);
        });
        stagger(ui, 1, |ui| {
            card::section(ui, t(Key::BasicInfo), "", |ui| {
                card::form(ui, |ui, f| {
                    copied = if d.grantee.is_empty() { f.info(ui, t(Key::U3ToWhom), card::Show::Empty(t(Key::WbNotRead))) } else { f.info(ui, t(Key::U3ToWhom), card::Show::Short(&d.grantee)) };
                    f.with(ui, t(Key::U3Window), "", |ui| span_trail(ui, d.window));
                    match &d.on_chain {
                        OnChain::Queued(said) => send = f.act(ui, t(Key::NavAnchoring), said, key::Key::new(t(Key::U3SendNow), Role::Guide)).clicked(),
                        OnChain::At(when) => {
                            f.key(("grant-anchoring", &row.id));
                            f.with(ui, t(Key::NavAnchoring), "", |ui| {
                                ui.label(egui::RichText::new(when).font(Type::MonoSmall.font()).color(c(C::Ink)));
                                let (r, _) = ui.allocate_exact_size(egui::vec2(tk::MARK, tk::MARK), egui::Sense::hover());
                                mark::paint_mark(ui.ctx(), ui.painter(), r.center(), lamp_mark(row.lamp), tk::MARK);
                            })
                        }
                        OnChain::Waiting => f.with(ui, t(Key::NavAnchoring), "", |ui| lamp_pill_ui(ui, row.lamp, at)),
                    }
                    let _ = f.info(ui, t(Key::U3Work), card::Show::Text(&d.record));
                    let _ = f.info(ui, t(Key::ExclusiveMark), card::Show::Text(&d.exclusive));
                    let _ = f.info(ui, t(Key::U3TermsDoc), d.doc.as_deref().map(card::Show::Text).unwrap_or(card::Show::Empty(t(Key::TermsDocNone))));
                    if let Some(o) = &d.other {
                        match o.row {
                            Some(_) => go_other = f.go(ui, o.label(), &o.line(), true, "").clicked(),
                            None => {
                                let _ = f.info(ui, o.label(), card::Show::Text(&o.line()));
                            }
                        }
                    }
                });
            });
        });
        stagger(ui, 2, |ui| {
            ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), tk::KEY_H), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = tk::S2;
                copy = key::show(ui, key::Key::new(t(Key::V2CopyCode), Role::Primary).enabled(ready)).clicked();
                export = key::show(ui, key::Key::new(t(Key::V2ExportGrantFile), Role::Secondary).enabled(ready).phase(export_phase)).clicked();
            });
        });
        stagger(ui, 3, |ui| details_card(ui, "grant-details", &d.details));
        stagger(ui, 4, |ui| {
            card::form(ui, |ui, f| {
                story = f.go(ui, t(Key::DoReadStory), d.history.as_deref().unwrap_or(""), true, "").clicked();
                if d.live {
                    revoke = f.pen(ui, t(Key::PageRevoke)).clicked();
                }
            });
        });
        tell_copied(ui.ctx(), copied);
        if copy {
            if let Applied::GrantCode { text } = self.act(Action::CopyGrantCode { grant: row.id.clone() }, now) {
                ui.ctx().copy_text(text);
                self.toasts.say(t(Key::U3CopiedGrantText), Tone::Note, now);
            }
        }
        if export {
            self.out_open(OutSheet::GrantFile(row.id.clone()));
        }
        if story {
            self.act(Action::ReadStory { grant: row.id.clone() }, now);
        }
        if matches!(d.on_chain, OnChain::Queued(_)) && send {
            self.send_this(row.id.clone(), now);
        }
        if revoke {
            self.ux.u3.revoking = Some(format!("#{}", row.seq));
            self.u3_open_confirm(U3Confirm::Revoke { grant: row.id.clone() });
        }
        if let (true, Some((_, id))) = (go_other, d.other.and_then(|o| o.row)) {
            self.push(Route::Grant(id), now);
        }
    }

    pub(super) fn out_open(&mut self, s: OutSheet) {
        let kits = self.shell.home.as_ref().map(|h| h.dir(crate::home::Slot::Kits).display().to_string()).unwrap_or_else(|| self.shell.documents.clone());
        match &s {
            OutSheet::GrantFile(_) if self.typed.gf_out.trim().is_empty() => self.typed.gf_out = kits,
            OutSheet::Badge(_) if self.typed.badge_out.trim().is_empty() => self.typed.badge_out = kits,
            _ => {}
        }
        if let OutSheet::GrantFile(id) = &s {
            self.typed.gf_listed = self.shell.home.as_ref().and_then(|h| crate::grantfilex::listed_original(h, id)).unwrap_or_default();
            self.typed.gf_original = false;
            self.typed.gf_sealed = false;
        }
        self.ux.out_waiting = false;
        self.ux.out_sheet = Some(s);
    }

    pub(super) fn out_sheet(&mut self, ctx: &egui::Context, now: f64) {
        let Some(s) = self.ux.out_sheet.take() else { return };
        if self.any_sheet() {
            return;
        }
        self.ux.out_sheet = Some(s.clone());
        let kind = match &s {
            OutSheet::GrantFile(_) => Some(crate::task::Kind::Gate),
            OutSheet::Badge(_) => Some(crate::task::Kind::Badge),
            OutSheet::Upstream(_) => None,
        };
        let running = kind.is_some_and(|k| self.shell.tasks.in_flight(k));
        if self.ux.out_waiting && !running {
            self.ux.out_waiting = false;
            self.ux.out_sheet = None;
            return;
        }
        let (title, row_key, at) = match &s {
            OutSheet::GrantFile(_) => (Key::V2ExportGrantFile, Key::IdStore, self.typed.gf_out.clone()),
            OutSheet::Badge(_) => (Key::V2MakeBadge, Key::IdStore, self.typed.badge_out.clone()),
            OutSheet::Upstream(_) => (Key::UpstreamDirName, Key::Folder, self.typed.vt_dir.clone()),
        };
        let ready = match &s {
            OutSheet::GrantFile(id) => self.opened.as_ref().is_some_and(|d| d.id == *id) && Self::landing_ok(&at),
            OutSheet::Badge(_) => Self::landing_ok(&at),
            OutSheet::Upstream(_) => true,
        };
        let phase = kind.map(|k| self.phase_of(k)).unwrap_or(Phase::Idle);
        let grant = match &s {
            OutSheet::GrantFile(id) => self.shell.rows.as_ref().and_then(|(r, _)| r.iter().find(|x| x.id.eq_ignore_ascii_case(id)).cloned()),
            _ => None,
        };
        let grant_say = grant.as_ref().map(|r| {
            let work = self.shell.grants.as_ref().and_then(|g| g.iter().find(|x| x.id.eq_ignore_ascii_case(&r.id)).map(|x| x.work.clone()));
            format!("#{} \u{b7} {}", r.seq, work.map(|w| self.work_label(&w)).unwrap_or_else(|| t(Key::WbNotRead).to_string()))
        });
        let (mut go, mut close, mut picked, mut cleared) = (false, false, None, false);
        let out = sheet::show(
            ctx,
            sheet::Spec::new("grant-folder", tk::SHEET_W),
            self,
            |ui, me| {
                sheet::title(ui, t(title), "");
                card::form(ui, |ui, f| {
                    if let Some(g) = grant_say.as_deref() {
                        let _ = f.info(ui, t(Key::KindGrant), card::Show::Text(g));
                    }
                    let clears = matches!(s, OutSheet::Upstream(_)) && !at.trim().is_empty();
                    if clears {
                        cleared = f.act_path(ui, t(row_key), &at, key::Key::new(t(Key::PickClear), Role::Secondary)).clicked();
                    } else {
                        folder_row(f, ui, t(row_key), &at);
                    }
                    if let OutSheet::GrantFile(_) = &s {
                        let listed = !me.typed.gf_listed.is_empty();
                        let name = if listed { width::file_name(&me.typed.gf_listed) } else { String::new() };
                        if f.switch(ui, t(Key::GrantPkgOriginal), &name, me.typed.gf_original && listed, listed) {
                            me.typed.gf_original = !me.typed.gf_original;
                        }
                        if f.switch(ui, t(Key::GrantPkgSealed), "", me.typed.gf_sealed, true) {
                            me.typed.gf_sealed = !me.typed.gf_sealed;
                        }
                    }
                });
                if let Some(k) = kind {
                    me.stage_line(ui, k);
                }
            },
            |ui, _me| {
                let k = match &s {
                    OutSheet::GrantFile(_) => key::Key::new(t(Key::V2ExportGrantFile), Role::Primary),
                    OutSheet::Badge(_) => key::Key::new(t(Key::V2MakeBadge), Role::Primary),
                    OutSheet::Upstream(_) => key::Key::new(t(Key::DoSetUpstream), Role::Primary),
                };
                let why = if Self::landing_ok(&at) { t(Key::GrantFileUnread).to_string() } else { still_needs(&[(true, row_key)]) };
                go = key::show(ui, k.enabled(ready).phase(phase).why(&why)).clicked();
                close = foot_cancel(ui, true);
                picked = foot_pick(ui, "grant-folder", crate::platform::Pick::Folder);
            },
        );
        if let Some(p) = picked {
            match &s {
                OutSheet::GrantFile(_) => self.typed.gf_out = p,
                OutSheet::Badge(_) => self.typed.badge_out = p,
                OutSheet::Upstream(_) => self.typed.vt_dir = p,
            }
        }
        if cleared {
            if let OutSheet::Upstream(grant) = &s {
                self.typed.vt_dir.clear();
                self.act(Action::SetUpstream { grant: grant.clone(), dir: String::new() }, now);
                self.ux.out_sheet = None;
                return;
            }
        }
        if close || out.esc {
            self.ux.out_sheet = None;
            self.ux.out_waiting = false;
            return;
        }
        if !go || running {
            return;
        }
        let started = match s {
            OutSheet::GrantFile(id) => {
                let original = if self.typed.gf_original { self.typed.gf_listed.clone() } else { String::new() };
                let grantee = self.shell.grants.as_ref().and_then(|g| g.iter().find(|x| x.id.eq_ignore_ascii_case(&id)).map(|x| x.grantee.clone())).unwrap_or_default();
                let seal_to = if self.typed.gf_sealed { grantee } else { String::new() };
                let a = Action::ExportGrantFile { id, to: self.typed.gf_out.clone(), original, seal_to, key: None };
                matches!(self.act(a, now), Applied::Started(crate::task::Kind::Gate))
            }
            OutSheet::Badge(grant) => {
                let out = match self.shell.home.as_ref() {
                    Some(_) => {
                        let chosen = crate::home::choose(
                            &crate::home::Kind::Bundle { stem: format!("badge-{}", grant.trim_start_matches("0x").chars().take(10).collect::<String>()) },
                            std::path::Path::new(self.typed.badge_out.trim()),
                        );
                        self.remember_landing(Out::Badge, &chosen);
                        chosen.at.display().to_string()
                    }
                    None => String::new(),
                };
                matches!(self.act(Action::ExportBadge { grant, out }, now), Applied::Started(crate::task::Kind::Badge))
            }
            OutSheet::Upstream(grant) => {
                let a = Action::SetUpstream { grant, dir: self.typed.vt_dir.clone() };
                self.act(a, now);
                false
            }
        };
        if started {
            self.ux.out_waiting = true;
        } else {
            self.ux.out_sheet = None;
        }
    }

    pub(super) fn grant_signed(&mut self) {
        let (upstream, work) = (self.typed.g_upstream.clone(), self.typed.g_work.clone());
        self.grant_form_fresh();
        if !upstream.trim().is_empty() {
            self.typed.g_upstream = upstream;
            self.typed.g_work = work;
        }
    }

    pub(super) fn grant_form_fresh(&mut self) {
        self.typed.g_grantee.clear();
        self.typed.g_work.clear();
        self.typed.g_history.clear();
        self.typed.g_terms.clear();
        self.typed.g_upstream.clear();
        self.typed.g_scope.clear();
        self.typed.g_exclusive = false;
        self.typed.g_start_day.clear();
        self.typed.g_start_at = Default::default();
        self.typed.g_lasts = Default::default();
        self.ux.u3.terms = None;
        self.ux.u3.grant_days = 30;
        self.ux.u3.grant_days_set = true;
        self.ux.u3.chain_time_asked = false;
    }

    fn grant_today(&self) -> datepick::Day {
        today_of(self.chain_now().unwrap_or((self.shell.clock)()))
    }

    pub(super) fn grant_form_page(&mut self, ui: &mut egui::Ui, now: f64) {
        self.takes_drops();
        self.grant_form(ui, None, now);
    }

    pub(super) fn grant_typed(&self) -> shown::Form<'_> {
        shown::Form {
            grantee: &self.typed.g_grantee,
            work: &self.typed.g_work,
            terms: &self.typed.g_terms,
            upstream: &self.typed.g_upstream,
            scope: &self.typed.g_scope,
            exclusive: self.typed.g_exclusive,
            from: &self.typed.g_from,
            to: &self.typed.g_to,
            days: self.ux.u3.grant_days,
            terms_file: self.ux.u3.terms.as_ref().map(|x| x.hex.as_str()),
        }
    }

    pub(super) fn grant_form(&mut self, ui: &mut egui::Ui, upstream: Option<String>, now: f64) {
        self.ensure_rows(now);
        self.ensure_grants(now);
        if !self.ux.u3.grant_days_set {
            self.ux.u3.grant_days = 30;
            self.ux.u3.grant_days_set = true;
        }
        if !self.ux.u3.chain_time_asked {
            self.ux.u3.chain_time_asked = true;
            self.auto(Action::ReadChainTime, now);
        }
        let key = format!("{}|{}|{}|{}", self.typed.g_work.trim(), self.typed.g_from.trim(), self.typed.g_to.trim(), self.shell.grants_gen);
        let whole = self.typed.g_from.trim().is_empty() == self.typed.g_to.trim().is_empty();
        if key != self.clash_key && self.shell.grants.is_some() {
            self.clash_key = key;
            if !self.typed.g_work.trim().is_empty() && whole {
                self.auto(Action::CheckClash { work: self.typed.g_work.clone(), from: self.typed.g_from.clone(), to: self.typed.g_to.clone() }, now);
            } else {
                self.shell.clash.clear();
            }
        }
        let chain_now = self.chain_now();
        let picked = if self.ux.u3.grant_days > 0 { None } else { custom_window(&self.typed.g_start_day, &self.typed.g_start_at, &self.typed.g_lasts, self.grant_today(), crate::when::zone()) };
        let (from, to) = span_of(self.ux.u3.grant_days, chain_now, picked);
        if self.typed.g_from != from || self.typed.g_to != to {
            self.typed.g_from = from;
            self.typed.g_to = to;
        }
        let custom = self.ux.u3.grant_days == 0;
        let judged = self.seen().grant_form(&self.grant_typed());
        let Judged { grantee_mixed, terms_mixed, upstream_mixed, grantee_shape, ready, why, window, from_words, to_words, between, no_span, clash, more, adv, stale } = judged;
        let queued = (upstream.is_some() && self.ux.u4.relicense_signed && self.shell.queue.len() > 0).then(|| self.shell.queue.len());
        let reveal = std::mem::take(&mut self.ux.u4.relicense_reveal);
        let recent = self.recent_addresses();
        let (mut confirm, mut to_queue, mut flip, mut cancel) = (false, false, false, false);
        if let Some(n) = queued {
            let top = ui.cursor().top();
            stagger(ui, 0, |ui| {
                card::form(ui, |ui, f| {
                    to_queue = f.act(ui, &fill1(Key::U4RecentQueued, &n.to_string()), "", key::Key::new(t(Key::GoAnchor), Role::Secondary)).clicked();
                });
            });
            if reveal {
                let row = egui::Rect::from_x_y_ranges(ui.max_rect().x_range(), top..=ui.cursor().top());
                ui.scroll_to_rect_animation(row, None, egui::style::ScrollAnimation::none());
                zikaron_ui::scroll::asked(ui.ctx());
            }
        }
        stagger(ui, 0, |ui| {
            fields::card(ui, |ui, st| {
                let check = if grantee_mixed {
                    Some((t(Key::U3AddrMixedCase), true))
                } else {
                    grantee_shape.then(|| (t(Key::KitToWhyAddress), true))
                };
                st.field(ui, t(Key::U3ToWhom), None, check, |ui, w| {
                    let heads: Vec<String> = recent.iter().map(|a| head_tail(a)).collect();
                    let items: Vec<menu::Item> = heads.iter().map(|h| menu::Item::Row(menu::Row { lead: t(Key::Address), label: h, mono: true, ..Default::default() })).collect();
                    let spec = pick::Spec { hint: t(Key::SearchAddress), empty: t(Key::SearchNone), w: PICK_W, dates: None };
                    let keep = |i: usize, q: &str, _: &str, _: &str| matches(q, &[&recent[i]]);
                    let mut picked = None;
                    let look = fields::Look { mono: true, bad: grantee_mixed || grantee_shape, ..Default::default() };
                    let _ = fields::joined(
                        ui,
                        &mut self.typed.g_grantee,
                        t(Key::U3ToWhomHint),
                        w,
                        look,
                        Some(|ui: &mut egui::Ui| picked = formparts::inner_pick(ui, "grant-recent", t(Key::U3RecentDots), true, false, !recent.is_empty(), &spec, &items, &keep)),
                    );
                    if let Some(i) = picked {
                        self.typed.g_grantee = recent[i].clone();
                    }
                });
                let file_look = fields::Look { icon: Some(Glyph::File), read_only: true, ..Default::default() };
                st.field(ui, t(Key::U3WhichWork), None, None, |ui, w| match &upstream {
                    Some(name) => {
                        let mut shown = name.clone();
                        let _ = fields::line(ui, &mut shown, "", w, file_look);
                    }
                    None => {
                        let lines = self.work_lines();
                        let current = lines.iter().find(|w| w.work.eq_ignore_ascii_case(self.typed.g_work.trim())).map(|w| format!("#{} \u{b7} {}", w.seq, w.name));
                        let label = t(if current.is_some() { Key::U3TermsSwap } else { Key::V2PickWorkBtn });
                        let hint = t(if lines.is_empty() { Key::U3NoWorksYet } else { Key::U3PickWorkHint });
                        let mut shown = current.clone().unwrap_or_default();
                        let mut open = false;
                        let _ = fields::joined(ui, &mut shown, hint, w, file_look, Some(|ui: &mut egui::Ui| open = formparts::inner_open(ui, label, !lines.is_empty()).clicked()));
                        if open {
                            self.ux.search.insert("grant-work", String::new());
                            self.ux.range.insert("grant-work", Default::default());
                            self.ux.u3.work_pick = true;
                        }
                    }
                });
                st.field(ui, t(Key::U3TermsFile), None, None, |ui, w| {
                    if self.ux.u3.terms.as_ref().map(|x| x.hex != self.typed.g_terms.trim()).unwrap_or(false) {
                        self.ux.u3.terms = None;
                    }
                    let mut pick = false;
                    match self.ux.u3.terms.as_ref().map(|x| (x.name.clone(), x.size.map(size_say).unwrap_or_default())) {
                        Some((name, size)) => {
                            let mut shown = if size.is_empty() { name } else { format!("{name} \u{b7} {size}") };
                            let _ = fields::joined(ui, &mut shown, "", w, file_look, Some(|ui: &mut egui::Ui| pick = fields::inner_face(ui, t(Key::U3TermsSwap)).clicked()));
                        }
                        None if !self.typed.g_terms.trim().is_empty() => {
                            let mut shown = t(Key::TermsTyped).to_string();
                            let _ = fields::line(ui, &mut shown, "", w, fields::Look { icon: Some(Glyph::Fingerprint), read_only: true, ..Default::default() });
                        }
                        None => {
                            let (d, key_hit) = formparts::drop_line(ui, "terms-file", t(Key::U3TermsDrop), t(Key::PickFile), true);
                            if let Some(p) = self.one_drop(&d, now) {
                                self.take_terms(&p, now);
                            } else if d.clicked || key_hit {
                                pick = true;
                            }
                        }
                    }
                    if let Some(p) = path_answer(ui.ctx(), egui::Id::new("zikaron-path-grant-terms"), pick, crate::platform::Pick::File) {
                        self.take_terms(&p, now);
                    }
                });
                let words = date_words();
                let today = self.grant_today();
                st.field(ui, t(Key::U3Window), None, None, |ui, w| {
                    let presets = [(7u32, t(Key::U3Days7)), (30, t(Key::U3Days30)), (90, t(Key::U3Days90)), (0, t(Key::U3Custom))];
                    let cells: Vec<seg::Cell> = presets.iter().map(|(_, l)| seg::Cell::from(*l)).collect();
                    let cur = presets.iter().position(|(d, _)| *d == self.ux.u3.grant_days).unwrap_or(3);
                    let need = Self::span_need(ui, &from_words, &between, &to_words, no_span);
                    let mut below = false;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 14.0;
                        if let Some(i) = seg::seg(ui, "grant-days", &cells, cur) {
                            if presets[i].0 == 0 && self.ux.u3.grant_days > 0 {
                                if let Some(w) = window {
                                    (self.typed.g_start_day, self.typed.g_start_at, self.typed.g_lasts) = custom_of(w, crate::when::zone());
                                }
                            }
                            self.ux.u3.grant_days = presets[i].0;
                        }
                        if ui.available_width() >= need + 14.0 {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| self.span_blocks(ui, &from_words, &between, &to_words, no_span, custom, today, &words));
                        } else {
                            below = true;
                        }
                    });
                    if below {
                        let layout = if no_span.is_some() { egui::Layout::left_to_right(egui::Align::Center) } else { egui::Layout::right_to_left(egui::Align::Center) };
                        ui.allocate_ui_with_layout(egui::vec2(w, 0.0), layout, |ui| self.span_blocks(ui, &from_words, &between, &to_words, no_span, custom, today, &words));
                    }
                });
                if custom {
                    let over = |cells: &[String], table: &[(Key, u64, u64)]| -> (Vec<bool>, String) {
                        let parts: Vec<(u64, u64)> = table.iter().map(|(_, most, unit)| (*most, *unit)).collect();
                        let bad = match lasts::read(cells, &parts) {
                            lasts::Read::Over(o) => o,
                            _ => vec![false; table.len()],
                        };
                        let said: Vec<String> = table.iter().zip(&bad).filter(|(_, b)| **b).map(|((unit, most, _), _)| crate::lang::filln(Key::CliLastsAtMost, &[t(*unit), &most.to_string()])).collect();
                        (bad, said.join(t(Key::ListJoin)))
                    };
                    let (start_bad, start_said) = over(&self.typed.g_start_at, &GRANT_START);
                    let start = custom_start(&self.typed.g_start_day, &self.typed.g_start_at, self.grant_today(), crate::when::zone()).unwrap_or(0);
                    let (lasts_bad, lasts_said) = over(&self.typed.g_lasts, &lasts_from(start));
                    let start_units: Vec<&str> = GRANT_START.iter().map(|(unit, _, _)| t(*unit)).collect();
                    let lasts_units: Vec<&str> = GRANT_LASTS.iter().map(|(unit, _, _)| t(*unit)).collect();
                    let typed = &mut self.typed;
                    st.pair(
                        ui,
                        |ui, st| {
                            let check = (!start_said.is_empty()).then_some((start_said.as_str(), true));
                            st.field(ui, t(Key::GrantStartAt), None, check, |ui, _| zikaron_ui::lasts::boxed(ui, "grant-start", &mut typed.g_start_at, &start_units, "0", &start_bad, true))
                        },
                        |ui, st| {
                            let check = (!lasts_said.is_empty()).then_some((lasts_said.as_str(), true));
                            st.field(ui, t(Key::GrantLasts), None, check, |ui, _| zikaron_ui::lasts::boxed(ui, "grant-lasts", &mut typed.g_lasts, &lasts_units, "0", &lasts_bad, true))
                        },
                    );
                }
            });
            ui.add_space(tk::S3 - ui.spacing().item_spacing.y);
            standing(ui, Mark::Warn, stale.as_deref());
            standing(ui, clash.0, Some(&clash.1));
        });
        stagger(ui, 1, |ui| {
            card::form(ui, |ui, f| {
                let _ = f.fold_from(ui, "grant-more", t(Key::U3GrantMore), &more, upstream.is_some(), |ui, f| {
                    flip = f.switch(ui, t(Key::GrantExclusive), t(Key::GrantExclusiveNote), self.typed.g_exclusive, true);
                    f.panel(ui, |ui| {
                        fields::stack(ui, |ui, st| {
                            let check = upstream_mixed.then(|| (t(Key::U3AddrMixedCase), true));
                            st.field(ui, t(Key::U3Upstream), None, check, |ui, w| {
                                fields::line(ui, &mut self.typed.g_upstream, "0x\u{2026}", w, fields::Look { mono: true, bad: upstream_mixed, ..Default::default() })
                            });
                            st.field(ui, t(Key::U3ScopeNote), Some(t(Key::U3Optional)), None, |ui, _| input::area_words(ui, &mut self.typed.g_scope, 2, ""));
                        });
                    });
                });
                let _ = f.fold(ui, "grant-adv", t(Key::U3MoreOptions), &adv, |ui, f| {
                    f.panel(ui, |ui| {
                        fields::stack(ui, |ui, st| {
                            let check = terms_mixed.then(|| (t(Key::U3AddrMixedCase), true));
                            st.field(ui, t(Key::U3TermsHash), None, check, |ui, w| {
                                fields::line(ui, &mut self.typed.g_terms, "0x\u{2026}", w, fields::Look { mono: true, bad: terms_mixed, ..Default::default() })
                            });
                        });
                    });
                });
            });
        });
        formparts::page_bar(ui, |ui| {
            confirm = key::show(ui, key::Key::new(t(Key::GrantConfirm), Role::Guide).enabled(ready).why(&why)).clicked();
            cancel = foot_cancel(ui, true);
        });
        if flip {
            self.typed.g_exclusive = !self.typed.g_exclusive;
        }
        if confirm {
            self.u3_open_confirm(U3Confirm::Grant);
        }
        if to_queue {
            self.go(Place::View(crate::nav::View::Works, crate::nav::tab::WORKS_PENDING), now);
        }
        if cancel {
            self.back(now);
        }
    }

    fn span_need(ui: &egui::Ui, from: &(String, String), between: &str, to: &(String, String), no_span: Option<&str>) -> f32 {
        match no_span {
            Some(s) => paint::galley(ui, s, Type::Body, c(C::Ink3)).size().x,
            None => datepick::span_width(ui, datepick::Block { month: &from.0, day: &from.1 }, between, datepick::Block { month: &to.0, day: &to.1 }),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn span_blocks(&mut self, ui: &mut egui::Ui, from: &(String, String), between: &str, to: &(String, String), no_span: Option<&str>, custom: bool, today: datepick::Day, words: &datepick::Words) {
        if let Some(s) = no_span {
            let room = ui.available_width();
            paint::line(ui, s, Type::Body, c(C::Ink3), room);
            return;
        }
        let start = custom.then(|| custom_start(&self.typed.g_start_day, &self.typed.g_start_at, today, crate::when::zone())).flatten();
        let [a, b] = datepick::span(ui, "grant-span", datepick::Block { month: &from.0, day: &from.1 }, between, datepick::Block { month: &to.0, day: &to.1 }, [custom, start.is_some()]);
        let Some(start) = start else { return };
        let shown = if self.typed.g_start_day.is_empty() { datepick::fmt(today) } else { self.typed.g_start_day.clone() };
        let mut day = shown.clone();
        if datepick::hang(ui, &datepick::block_salt("grant-span", 0), &a, &mut day, None, today, words) && day != shown {
            self.typed.g_start_day = day;
        }
        let mut end = self.typed.g_to.trim().parse::<u64>().map(|b| datepick::fmt(ymd(b))).unwrap_or_default();
        if datepick::hang(ui, &datepick::block_salt("grant-span", 1), &b, &mut end, Some(ymd(start)), today, words) {
            if let Some(lasts) = datepick::parse(&end).and_then(|e| lasts_to(&self.typed.g_start_day, &self.typed.g_start_at, e, today, crate::when::zone())) {
                self.typed.g_lasts = lasts;
            }
        }
    }

    pub(super) fn take_terms(&mut self, path: &str, now: f64) {
        match crate::anchorx::of_file(std::path::Path::new(path)) {
            Ok(x) => {
                let name = width::file_name(&x.subject);
                self.typed.g_terms = x.hex();
                self.ux.u3.terms = Some(TermsFile { path: path.to_string(), name, size: x.size, hex: x.hex() });
            }
            Err(f) => self.say_fault(&f, now),
        }
    }

    pub(super) fn anchor_key(&self) -> Key {
        self.seen().anchor_key()
    }
}

const WORK_LIST_H: f32 = 300.0;

impl Win {
    pub(super) fn grant_work_pick_sheet(&mut self, ctx: &egui::Context) {
        if !self.ux.u3.work_pick {
            return;
        }
        let lines = self.work_lines();
        let mut typed = (self.ux.search.get("grant-work").cloned().unwrap_or_default(), self.ux.range.get("grant-work").cloned().unwrap_or_default());
        let today = (self.shell.clock)();
        let current = self.typed.g_work.trim().to_string();
        let (mut chosen, mut close) = (None, false);
        let out = sheet::show(
            ctx,
            sheet::Spec::new("grant-work-pick", tk::SHEET_WIDE),
            self,
            |ui, _me| {
                sheet::title(ui, t(Key::V2PickWorkBtn), "");
                search_row(ui, "grant-work", &mut typed.0, t(Key::SearchWorks), &mut typed.1, today);
                let seq = |w: &WorkLine| format!("#{}", w.seq);
                let kept: Vec<&WorkLine> = lines.iter().filter(|w| matches(&typed.0, &[&w.name, &w.work, &seq(w)]) && crate::when::within(w.row.anchored_at, &typed.1 .0, &typed.1 .1)).collect();
                if kept.is_empty() {
                    paint::text(ui, t(if lines.is_empty() { Key::U3NoWorksYet } else { Key::SearchNone }), Type::Note, c(C::Ink3));
                    return;
                }
                zikaron_ui::scroll::nested(ui, egui::ScrollArea::vertical().id_salt("grant-work-list").max_height(WORK_LIST_H), |ui| {
                    card::form(ui, |ui, f| {
                        for w in kept {
                            let (open, why) = work_why(w);
                            let at = w.row.anchored_at.map(crate::when::when).unwrap_or_else(|| t(Key::V2StateLanded).to_string());
                            let (resp, _) = f.choice(
                                ui,
                                open,
                                w.work.eq_ignore_ascii_case(&current),
                                |ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    paint::text(ui, &seq(w), Type::MonoSmall, c(C::Ink3));
                                    let room = (ui.available_width() - 8.0).max(0.0);
                                    let r = paint::line(ui, &w.name, Type::Body, if open { c(C::Ink) } else { c(C::Ink3) }, room);
                                    if w.deleted.is_some() {
                                        ui.painter().hline(r.rect.x_range(), r.rect.center().y, egui::Stroke::new(1.0_f32, c(C::Ink3)));
                                    }
                                },
                                |ui| {
                                    paint::text(ui, &at, Type::Small, c(C::Ink3));
                                    if let Some((s, tone)) = why {
                                        let _ = mark::pill(ui, s, tone);
                                    }
                                },
                            );
                            if open && resp.clicked() {
                                chosen = Some((w.work.clone(), w.id.clone()));
                            }
                        }
                    });
                });
            },
            |ui, _me| {
                if foot_cancel(ui, true) {
                    close = true;
                }
            },
        );
        self.ux.search.insert("grant-work", typed.0);
        self.ux.range.insert("grant-work", typed.1);
        if let Some((work, id)) = chosen {
            self.typed.g_work = work;
            self.typed.g_history = id;
            close = true;
        }
        if out.esc || close {
            self.ux.u3.work_pick = false;
        }
    }
}

fn grants_listed(all: shown::Grants) -> (&'static str, Listed, usize) {
    let (empty, migratable) = (all.empty_said(), all.migratable);
    let listed = all
        .rows
        .into_iter()
        .map(|g| {
            let row = table::Row {
                cells: vec![
                    match g.link {
                        Some(link) => table::Cell::Two(g.work, link),
                        None => table::Cell::Text(g.work),
                    },
                    table::Cell::Short(g.span),
                    table::Cell::Mono(g.no),
                    table::Cell::Pill(t(badge_key(g.badge)).to_string(), badge_tone(g.badge)),
                    table::Cell::Mark(lamp_mark(g.lamp)),
                ],
                click: true,
                gone: false,
                on: false,
            };
            (row, g.id)
        })
        .collect();
    (empty, listed, migratable)
}
