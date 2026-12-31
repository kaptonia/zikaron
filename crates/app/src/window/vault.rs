use super::*;
use crate::shown::held::{HeldRow, Holdings, Note, Stop};

const VERDICT_W: f32 = 120.0;

impl Win {
    pub(super) fn ensure_held(&mut self, now: f64) {
        if self.shell.held.is_some() || self.shell.home.is_none() || self.shell.tasks.attempted(crate::task::Kind::Held) {
            return;
        }
        self.auto(Action::ListHeld, now);
    }

    pub(super) fn held_record_name(&self, grant: &str) -> String {
        self.seen().held_record_name(grant)
    }

    pub(super) fn held_title(&self, grant: &str) -> String {
        self.held_record_name(grant)
    }

    pub(super) fn vault_acts(&mut self, ui: &mut egui::Ui, now: f64) {
        self.ensure_held(now);
        let (_s, r) = page::Page::new().primary(ui, t(Key::V2AddGrant));
        if r.clicked() {
            self.u4_import_open();
        }
        if self.long_key(ui, t(Key::U4ReviewAll), Role::Secondary, true, crate::task::Kind::Review) {
            self.act(Action::ReviewVault, now);
        }
        let cells = [seg::Cell::from(t(Key::U3FilterAll)), seg::Cell::from(t(Key::U4ByIssuer))];
        if let Some(i) = seg::seg(ui, "vault-by", &cells, usize::from(self.ux.u4.vault_by_issuer)) {
            self.ux.u4.vault_by_issuer = i == 1;
        }
    }

    pub(super) fn vault_page(&mut self, ui: &mut egui::Ui, now: f64) {
        self.ensure_held(now);
        let rejected = self.seen().rejected();
        let mut query = self.ux.search.get("vault").cloned().unwrap_or_default();
        let mut range = self.ux.range.get("vault").cloned().unwrap_or_default();
        let today = (self.shell.clock)();
        let mut open: Option<String> = None;
        stagger(ui, 0, |ui| search_row(ui, "vault", &mut query, t(Key::SearchVault), &mut range, today));
        for (file, said, why) in &rejected {
            states::err_box(ui, &format!("vault-rej-{file}"), said, t(Key::U4RejectedNext), t(Key::U3RawError), why);
        }
        if self.shell.held.as_ref().is_none_or(|h| h.is_empty()) {
            stagger(ui, 1, |ui| card::card(ui, |ui| states::empty(ui, Glyph::Vault, t(if self.shell.held.is_some() { Key::U4VaultEmpty } else { Key::WbNotRead }))));
            self.ux.search.insert("vault", query);
            self.ux.range.insert("vault", range);
            return;
        }
        let by_issuer = self.ux.u4.vault_by_issuer;
        let (view, generation) = kept(ui.ctx(), self.shell.moved, "vault", (&query, &range, by_issuer), || {
            holdings_listed(ui, self.seen().holdings(&query, &range, by_issuer), by_issuer)
        });
        let (pill_w, tables) = (view.0, &view.1);
        let cols: Vec<table::Column> = [
            Some(table::col(t(Key::U3Work), table::Col::Fr(1.0))),
            (!by_issuer).then(|| table::col(t(Key::U3Issuer), table::Col::Fr(0.8))),
            Some(table::col(t(Key::U3Window), table::Col::Auto { min: 120.0, max: 320.0 })),
            Some(table::col(t(Key::U4RecordFirstAt), table::Col::Px(190.0))),
            Some(table::col(t(Key::U3Verdict), table::Col::Px(pill_w))),
        ]
        .into_iter()
        .flatten()
        .collect();
        let spec = table::Spec::new(&cols, generation).head(true);
        if by_issuer {
            for (gi, (title, rows)) in tables.iter().enumerate() {
                match title {
                    Some(title) => stagger(ui, gi + 1, |ui| {
                        card::section(ui, title, "", |ui| {
                            if let Some(id) = listed_table(ui, &format!("vault-{gi}"), spec, rows) {
                                open = Some(id);
                            }
                        });
                    }),
                    None => {
                        let title = format!("{} \u{b7} {}", t(Key::U4NotChecked), t(Key::U4ReviewToGroup));
                        card::section(ui, &title, "", |ui| {
                            if let Some(id) = listed_table(ui, "vault-loose", spec, rows) {
                                open = Some(id);
                            }
                        });
                    }
                }
            }
            if tables.is_empty() {
                card::card(ui, |ui| states::empty(ui, Glyph::Search, t(Key::SearchNone)));
            }
        } else if let Some((_, rows)) = tables.first() {
            stagger(ui, 1, |ui| {
                if let Some(id) = listed_table(ui, "vault", spec.empty(t(Key::SearchNone)), rows) {
                    open = Some(id);
                }
            });
        }
        self.ux.search.insert("vault", query);
        self.ux.range.insert("vault", range);
        if let Some(id) = open {
            self.typed.vt_grant = id.clone();
            self.typed.vt_dir = self.seen().upstream_dir(&id).unwrap_or_default();
            self.push(Route::Held(id), now);
        }
    }

    pub(super) fn held_detail(&mut self, ui: &mut egui::Ui, id: &str, now: f64) {
        self.ensure_held(now);
        let Some(h) = self.shell.held.clone().unwrap_or_default().into_iter().find(|x| x.id.eq_ignore_ascii_case(id)) else {
            states::empty(ui, Glyph::Vault, t(if self.shell.held.is_some() { Key::DetailGone } else { Key::WbNotRead }));
            return;
        };
        let d = self.seen().holding(&h);
        stagger(ui, 0, |ui| {
            card::hero(ui, &d.name, &d.issuer, false, &[card::HeroPill { words: d.pill.0.clone(), tone: d.pill.1, live: false }]);
        });
        if d.judged || !d.notes.is_empty() {
            stagger(ui, 1, |ui| {
                for n in &d.notes {
                    match n {
                        Note::Revoked(raw) => {
                            states::err_box(ui, "held-revoked", t(Key::U4RevokedWhat), t(Key::U4RevokedNext), t(Key::U3RawError), raw);
                        }
                        Note::Say(said) => states::note_box(ui, said),
                        Note::Missed(said) => states::okline(ui, Mark::Warn, said),
                    }
                }
            });
        }
        let mut copied = None;
        stagger(ui, 2, |ui| {
            card::section(ui, t(Key::BasicInfo), "", |ui| {
                card::form(ui, |ui, f| {
                    copied = f.info(ui, t(Key::U3Issuer), card::Show::Short(&h.author));
                    f.with(ui, t(Key::U3Window), "", |ui| super::grants::span_trail(ui, h.window));
                    let _ = f.info(ui, t(Key::U4RecordFirstAt), card::Show::Mono(&d.first));
                    let _ = f.info(ui, t(Key::U4Remaining), card::Show::Text(&d.remaining));
                    let _ = f.info(ui, t(Key::U4Upstream), h.upstream.as_deref().map(card::Show::Short).unwrap_or(card::Show::Empty(t(Key::U4NoUpstream))));
                });
            });
        });
        tell_copied(ui.ctx(), copied);
        let badge_phase = self.phase_of(crate::task::Kind::Badge);
        let (mut badge, mut relicense, mut set_upstream) = (false, false, false);
        let made = self.seen().badge_made(id).cloned();
        stagger(ui, 3, |ui| {
            card::section(ui, t(Key::PageBadge), "", |ui| {
                card::form(ui, |ui, f| {
                    badge = f.act(ui, t(Key::V2MakeBadge), if made.is_some() { t(Key::U4BadgeMade) } else { "" }, key::Key::new(t(Key::V2MakeBadge), Role::Secondary).phase(badge_phase)).clicked();
                    if let Some(b) = made.as_ref() {
                        let _ = f.info(ui, t(Key::U3Hops), card::Show::Text(&fill1(Key::CheckHopsCount, &b.hops.to_string())));
                        let _ = f.info(ui, t(Key::U4BadgeText), card::Show::Mono(&width::file_name(&b.txt.display().to_string())));
                        let _ = f.info(ui, t(Key::U4BadgeImage), card::Show::Mono(&width::file_name(&b.svg.display().to_string())));
                        f.free(ui, |ui| {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                                motion::swap(ui, egui::Id::new("held-badge"), motion::key_of(&b.txt), |ui| paint::qr(ui, &b.modules, 116.0));
                            });
                        });
                    }
                    if d.green {
                        relicense = f.go(ui, t(Key::V2RelicenseOthers), "", true, "").clicked();
                    }
                });
            });
        });
        stagger(ui, 4, |ui| {
            card::form(ui, |ui, f| {
                set_upstream = match d.saved_dir.as_deref() {
                    Some(dir) => f.act_path(ui, t(Key::UpstreamDirName), dir, key::Key::new(t(Key::DoChangeDir), Role::Secondary)),
                    None => f.act(ui, t(Key::UpstreamDirName), t(Key::SetNone), key::Key::new(t(Key::DoChangeDir), Role::Secondary)),
                }
                .clicked();
            });
        });
        let refs: Vec<(&str, Val)> = d.details.iter().map(|(a, b)| (a.as_str(), b.clone())).collect();
        stagger(ui, 5, |ui| details_card(ui, "held-details", &refs));
        if badge {
            self.out_open(super::grants::OutSheet::Badge(h.id.clone()));
        }
        if relicense {
            self.u4_confirm_open(U4Confirm::Relicense { grant: h.id.clone() });
        }
        if set_upstream {
            self.typed.vt_dir = d.saved_dir.unwrap_or_default();
            self.out_open(super::grants::OutSheet::Upstream(h.id.clone()));
        }
    }

    pub(super) fn on_relicense_page(&mut self) -> bool {
        self.route() == Route::Relicense
    }

    pub(super) fn relicense_page(&mut self, ui: &mut egui::Ui, now: f64) {
        self.takes_drops();
        let upstream = self.typed.g_upstream.trim().to_string();
        let x = self.seen().relicense(&upstream);
        stagger(ui, 0, |ui| {
            card::form(ui, |ui, f| {
                let _ = f.info(ui, t(Key::U3Work), card::Show::Text(&x.name));
                let _ = f.info(ui, t(Key::U3Issuer), card::Show::Text(&x.issuer));
                f.with(ui, t(Key::U4WindowCap), "", |ui| super::grants::span_trail(ui, x.window));
            });
            details_card(
                ui,
                "relicense-page-details",
                &[
                    (t(Key::U4Upstream), if upstream.is_empty() { Val::text(t(Key::None_)) } else { Val::mono(upstream.clone()) }),
                    (t(Key::U3Issuer), Val::mono(x.author.clone())),
                ],
            );
        });
        match x.stop {
            None => self.grant_form(ui, Some(x.name), now),
            Some(Stop::Key) => {
                states::err_box(ui, "relic-key", t(Key::U4NeedKeyWhat), t(Key::U4NeedKeyNext), t(Key::U3RawError), "");
                let mut go = false;
                card::form(ui, |ui, f| go = f.go(ui, t(Key::U4GoKeys), "", true, "").clicked());
                if go {
                    self.wizard_open(crate::nav::Step::Key);
                }
            }
            Some(Stop::Fetch(title)) => {
                let mut fetch = false;
                card::form(ui, |ui, f| fetch = f.act(ui, &title, "", key::Key::new(t(Key::DoFetchLedger), Role::Primary)).clicked());
                if fetch {
                    self.go(Place::Settings(crate::nav::Section::Data), now);
                }
            }
            Some(Stop::Genesis) => {
                self.genesis_offered();
                states::err_box(ui, "relic-genesis", t(Key::U4NeedLedgerWhat), t(Key::U4NeedLedgerNext), t(Key::U3RawError), "");
                let mut go = false;
                card::form(ui, |ui, f| go = f.go(ui, t(Key::WizGenesisTitle), "", true, "").clicked());
                if go {
                    self.wizard_open(crate::nav::Step::Genesis);
                }
            }
        }
    }
}

fn holdings_listed(ui: &egui::Ui, all: Holdings, by_issuer: bool) -> (f32, Vec<(Option<String>, Listed)>) {
    let pill_w = all.words.iter().map(|w| mark::pill_w(ui, w, false)).fold(VERDICT_W, f32::max).min(260.0).ceil();
    let row = |r: HeldRow| {
        let mut cells = vec![table::Cell::Text(r.name)];
        if !by_issuer {
            cells.push(table::Cell::Text(r.issuer));
        }
        cells.extend([table::Cell::Short(r.span), if r.first_read { table::Cell::Mono(r.first) } else { table::Cell::Text(r.first) }, table::Cell::Pill(r.verdict, r.tone)]);
        (table::Row { cells, click: true, gone: false, on: false }, r.id)
    };
    (pill_w, all.tables.into_iter().map(|(title, rows)| (title, rows.into_iter().map(row).collect())).collect())
}
