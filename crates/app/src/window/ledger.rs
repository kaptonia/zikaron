use super::*;
use super::works::{detail_acts, detail_basics, detail_hero, DATE_W};
use crate::shown::ledger::{Entries, EntryRow, Last};

pub(super) use crate::shell::SendNow;

impl Win {
    pub(super) fn ensure_rows(&mut self, now: f64) {
        if self.rows_askable() {
            self.auto(Action::ReadLedger, now);
        }
    }

    pub(super) fn rows_askable(&self) -> bool {
        turn::rows_askable(&self.shell)
    }

    pub(super) fn ensure_grants(&mut self, now: f64) {
        if self.shell.grants_current() || self.shell.home.is_none() || self.shell.tasks.attempted(crate::task::Kind::Grants) {
            return;
        }
        self.auto(Action::ReadGrants, now);
    }

    pub(super) fn chain_now(&self) -> Option<u64> {
        self.shell.chain_now()
    }

    pub(super) fn ledger_acts(&mut self, ui: &mut egui::Ui, now: f64) {
        self.ensure_rows(now);
        let items = [menu::row(t(Key::U3AnnotateGo))];
        if menu::menu_key(ui, "ledger-more", t(Key::NavMore), false, 190.0, &items).is_some() {
            self.annotate_open(String::new());
        }
        let cells = [seg::Cell::from(t(Key::U3FilterAll)), seg::Cell::from(t(Key::LedgerUnconfirmed)), seg::Cell::from(t(Key::KindGrant))];
        if let Some(i) = seg::seg(ui, "ledger-filter", &cells, self.ux.u3.led_filter) {
            self.ux.u3.led_filter = i;
        }
    }

    pub(super) fn ledger_page(&mut self, ui: &mut egui::Ui, now: f64) {
        self.ensure_rows(now);
        self.ensure_grants(now);
        stagger(ui, 0, |ui| self.audit_strip(ui, now));
        let read = self.shell.rows.is_some();
        let mut query = self.ux.search.get("ledger").cloned().unwrap_or_default();
        let mut range = self.ux.range.get("ledger").cloned().unwrap_or_default();
        let today = (self.shell.clock)();
        stagger(ui, 1, |ui| search_row(ui, "ledger", &mut query, t(Key::SearchLedger), &mut range, today));
        let hide = self.seen().hides_local();
        let filter = self.ux.u3.led_filter;
        let (view, generation) = kept(ui.ctx(), self.shell.moved, "ledger", (&query, &range, hide, filter), || {
            entries_listed(self.seen().entries(&query, &range, hide, filter))
        });
        let (none_at_all, all, split) = (&view.0, &view.1, &view.2);
        let mut open: Option<String> = None;
        let offer = if read { self.shell.set_up() } else { None };
        let set_up_here = offer.is_some();
        let marked: Option<String> = match offer {
            Some(crate::shell::SetUp::Fetch) => self.shell.unfetched.as_ref().map(crate::shown::alerts::mark_title),
            Some(crate::shell::SetUp::Create) | None => None,
        };
        if offer == Some(crate::shell::SetUp::Create) {
            self.genesis_offered();
        }
        let (mut set_up, mut fetch) = (false, false);
        stagger(ui, 2, |ui| {
            let create = || key::Key::new(t(Key::WizGenesisTitle), Role::Primary);
            let fetch_key = || key::Key::new(t(Key::DoFetchLedger), Role::Primary);
            let empty = self.seen().entries_empty(*none_at_all, &query, &range);
            if set_up_here && all.is_empty() {
                match &marked {
                    Some(title) => card::form(ui, |ui, f| fetch = f.act(ui, title, "", fetch_key()).clicked()),
                    None => card::form(ui, |ui, f| set_up = f.act(ui, empty, "", create()).clicked()),
                }
                return;
            }
            let cols = [table::SEQ, table::TYPE, table::col("", table::Col::Fr(1.0)), table::col("", table::Col::Px(DATE_W)), table::MARK];
            match split {
                None => open = listed_table(ui, "ledger", table::Spec::new(&cols, generation).empty(empty), all),
                Some((new, old)) => {
                    open = listed_table(ui, "ledger", table::Spec::new(&cols, generation).empty(empty), new);
                    ui.add_space(tk::CARD_GAP);
                    card::section(ui, t(Key::SegOld), "", |ui| {
                        if let Some(id) = listed_table(ui, "ledger-old", table::Spec::new(&cols, generation).empty(empty), old) {
                            open = Some(id);
                        }
                    });
                }
            }
            if set_up_here {
                ui.add_space(tk::CARD_GAP);
                match &marked {
                    Some(title) => card::form(ui, |ui, f| fetch = f.act(ui, title, "", fetch_key()).clicked()),
                    None => card::form(ui, |ui, f| set_up = f.act(ui, t(Key::AuRoot), "", create()).clicked()),
                }
            }
        });
        if set_up {
            self.wizard_open(crate::nav::Step::Genesis);
        }
        if fetch {
            self.go(Place::Settings(Section::Data), now);
        }
        self.ux.search.insert("ledger", query);
        self.ux.range.insert("ledger", range);
        if let Some(id) = open {
            self.push(Route::Entry(id), now);
        }
    }

    fn audit_strip(&mut self, ui: &mut egui::Ui, now: f64) {
        let strip = self.seen().strip();
        let check = self.shell.audit.as_ref().map(|a| (self.seen().audit_body(a), audit_details(ui, self.seen().audit_details(a, self.ux.now))));
        let (mut send_all, mut bump_open, mut copied, mut upgrade) = (false, false, None, false);
        card::form(ui, |ui, f| {
            send_all = f.summary(ui, Glyph::Queue, card::Tint::Blue, t(Key::WbAudit), Some((strip.mark, strip.state)), &strip.total, |ui| strip.sendable && key::key(ui, t(Key::U3SendAll), Role::Secondary, strip.ready).clicked());
            if strip.upgrade {
                upgrade = f.act(ui, t(Key::UpPending), "", key::Key::new(t(Key::Continue), Role::Primary)).clicked();
            }
            if strip.root_missing {
                let _ = f.info(ui, t(Key::AuRoot), card::Show::Mark(Mark::Bad, t(Key::U3RootUnanchored)));
            }
            match &strip.last {
                Last::Bump { unheld, .. } => {
                    let k = key::Key::new(t(if *unheld { Key::U3ResendKey } else { Key::U3BumpKey }), Role::Secondary);
                    bump_open = f.act(ui, t(Key::U3LastSend), if *unheld { t(Key::U3Unheld) } else { "" }, k).clicked();
                }
                Last::Spent(why) => {
                    let _ = f.info(ui, t(Key::U3LastSend), card::Show::Text(why));
                }
                Last::Unpriced(why) => {
                    let _ = f.info(ui, t(Key::U3LastSend), card::Show::Text(why));
                }
                Last::Batch(_) => copied = self.last_batch_rows(ui, f),
            }
            copied = copied.take().or(f
                .fold_held(ui, "ledger-check", t(Key::PageAudit), &strip.summary, &mut self.ux.u3.audit_open, |ui, f| match &check {
                    Some((rows, (details, widest))) => {
                        f.free(ui, |ui| states::checks(ui, rows, true));
                        f.detail_rows(ui, "ledger-check-details", details, *widest)
                    }
                    None => {
                        f.note(ui, t(Key::U3AuditNeverHint));
                        None
                    }
                })
                .flatten());
        });
        tell_copied(ui.ctx(), copied);
        if let (true, Last::Bump { tx, .. }) = (bump_open, &strip.last) {
            self.u3_open_confirm(U3Confirm::Bump { tx: tx.clone() });
        }
        if send_all {
            self.send_all_unanchored(now);
        }
        if upgrade {
            self.upgrade_sheet_open();
        }
    }

    pub(super) fn send_now(&self) -> SendNow {
        self.seen().send_now()
    }

    pub(super) fn send_all_ready(&self) -> bool {
        self.seen().send_all_ready()
    }

    pub(super) fn send_waits(&self) -> Option<&'static str> {
        self.seen().send_waits()
    }

    pub(super) fn send_all_unanchored(&mut self, now: f64) {
        for (id, fresh) in self.seen().unanchored_now() {
            if fresh {
                self.act(Action::QueueEntry { id }, now);
            }
        }
        let count = self.shell.sendable_here();
        if count > 0 {
            self.u3_open_confirm(U3Confirm::Send { count });
        } else if let Some(w) = self.send_waits() {
            self.toasts.say(w.to_string(), Tone::Note, now);
        }
    }

    pub(super) fn send_this(&mut self, own: String, now: f64) {
        self.card_for(own);
        if self.ux.u3.confirm.is_none() {
            if let Some(w) = self.send_waits() {
                self.toasts.say(w.to_string(), Tone::Note, now);
            }
        }
    }

    pub(super) fn entry_detail(&mut self, ui: &mut egui::Ui, id: &str, now: f64) {
        use zikaron_glue::book::Kind as E;
        self.ensure_rows(now);
        let rows_all: Vec<crate::ledgerx::Row> = self.shell.rows.as_ref().map(|(r, _)| r.clone()).unwrap_or_default();
        let Some(row) = rows_all.iter().find(|r| r.id.eq_ignore_ascii_case(id)).cloned() else {
            states::empty(ui, Glyph::Ledger, t(if self.shell.rows.is_some() { Key::DetailGone } else { Key::WbNotRead }));
            return;
        };
        if row.kind == E::Grant {
            self.grant_detail(ui, &row, now);
            return;
        }
        let mut confirm: Option<U3Confirm> = None;
        let mut send_this = false;
        let mut queue_it = false;
        let mut to_kit = false;
        let mut to_grant = false;
        let mut annotate = false;
        let files = if row.kind == E::History { self.files_of(&row.id, now) } else { Vec::new() };
        let d = self.seen().entry(&row, &files);
        stagger(ui, 0, |ui| detail_hero(ui, &d));
        stagger(ui, 1, |ui| {
            card::section(ui, t(Key::BasicInfo), "", |ui| {
                card::form(ui, |ui, f| detail_basics(ui, f, &d));
            });
        });
        let Some(acts) = &d.acts else { return };
        stagger(ui, 2, |ui| {
            let hit = detail_acts(ui, acts);
            if hit.send.is_some() {
                send_this = true;
            }
            queue_it = hit.queue;
            to_kit = hit.kit;
            to_grant = hit.grant;
            annotate = hit.annotate;
        });
        stagger(ui, 3, |ui| details_card(ui, "entry-details", &d.details));
        if d.delete {
            stagger(ui, 4, |ui| {
                card::form(ui, |ui, f| {
                    if f.danger(ui, t(Key::V2DeleteWork)).clicked() {
                        confirm = Some(U3Confirm::Retract { subject: row.id.clone() });
                    }
                });
            });
        }
        if to_kit {
            self.typed.pick_ids = row.id.to_ascii_lowercase();
            self.typed.pick_from.clear();
            self.typed.pick_to.clear();
            self.go(Place::View(crate::nav::View::Works, crate::nav::tab::WORKS_KIT), now);
        }
        if to_grant {
            if let Some(w) = row.work.clone() {
                self.typed.g_work = w;
                self.typed.g_history = row.id.clone();
            }
            self.go(Place::View(crate::nav::View::Grants, crate::nav::tab::GRANTS_NEW), now);
        }
        if queue_it {
            self.act(Action::QueueEntry { id: row.id.clone() }, now);
        }
        if annotate {
            self.annotate_open(row.id.clone());
        }
        if let Some(cf) = confirm {
            self.u3_open_confirm(cf);
        }
        if send_this {
            self.send_this(row.id.clone(), now);
        }
    }
}

fn entries_listed(all: Entries) -> (bool, Listed, Option<(Listed, Listed)>) {
    let row = |r: &EntryRow| {
        let cells = vec![table::Cell::Seq(r.seq), table::Cell::Tag(r.tag.to_string()), table::Cell::Text(r.summary.clone()), table::Cell::Mono(r.first.clone()), table::Cell::Mark(lamp_mark(r.lamp))];
        (table::Row { cells, click: true, gone: r.struck, on: false }, r.id.clone())
    };
    let split = all.split().then(|| {
        let (old, new): (Vec<&EntryRow>, Vec<&EntryRow>) = all.rows.iter().partition(|r| r.old);
        (new.into_iter().map(row).collect(), old.into_iter().map(row).collect())
    });
    (all.none, all.rows.iter().map(row).collect(), split)
}

fn audit_details(ui: &egui::Ui, rows: Vec<(&'static str, Val)>) -> (Vec<(&'static str, card::Detail)>, f32) {
    let widest = rows
        .iter()
        .flat_map(|(k, _)| [Some(*k), crate::lang::twin(k)])
        .flatten()
        .map(|k| paint::galley(ui, k, Type::Note, c(C::Ink)).size().x)
        .fold(0.0, f32::max);
    let shown = rows
        .into_iter()
        .map(|(k, v)| {
            let v = match v {
                Val::Mono(x) => card::Detail::Mono(x),
                Val::Text(x) | Val::Figure(x) | Val::Quiet(x) | Val::Mark(_, x) => card::Detail::Text(x),
                Val::Amount(a) => card::Detail::Text(a.shown),
                Val::Loading(_) => card::Detail::Text(String::new()),
            };
            (k, v)
        })
        .collect();
    (shown, widest)
}
