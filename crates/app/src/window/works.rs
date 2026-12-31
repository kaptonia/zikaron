use super::*;
use crate::shown::works::{self as shown, Anchoring, Detail, DetailActs};

pub(super) const DATE_W: f32 = 200.0;

const STATE_W: f32 = 160.0;
pub(super) const STATE_MAX_W: f32 = 200.0;

const DROP_ROW_H: f32 = 84.0;

impl Win {
    pub(super) fn work_lines_kept(&self, ctx: &egui::Context) -> std::sync::Arc<Vec<WorkLine>> {
        kept(ctx, self.shell.moved, "work-lines", self.shell.chain_now(), || self.work_lines()).0
    }

    pub(super) fn work_lines(&self) -> Vec<WorkLine> {
        self.seen().work_lines()
    }

    pub(super) fn works(&mut self, ui: &mut egui::Ui, now: f64) {
        self.ensure_rows(now);
        self.ensure_grants(now);
        let mut open: Option<String> = None;
        let mut new_record: Option<String> = None;
        let mut query = self.ux.search.get("works").cloned().unwrap_or_default();
        let mut range = self.ux.range.get("works").cloned().unwrap_or_default();
        let today = (self.shell.clock)();
        stagger(ui, 0, |ui| {
            let d = zikaron_ui::dropline::inline(ui, "works-new", Some(Glyph::Inbox), t(Key::WbDropTitle), t(Key::DropClickAny), DROP_ROW_H, true);
            new_record = self.drop_or_pick(ui.ctx(), "works-new", &d, crate::platform::Pick::FileOrFolder, now);
        });
        stagger(ui, 1, |ui| search_row(ui, "works", &mut query, t(Key::SearchWorks), &mut range, today));
        let at = self.seen().remembered_at();
        let hide = self.seen().hides_local();
        let (view, generation) = kept(ui.ctx(), self.shell.moved, "works", (&query, &range, at, hide), || {
            works_listed(self.seen().works(&query, &range, at, hide))
        });
        stagger(ui, 2, |ui| {
            let cols = [table::col(t(Key::U3Work), table::Col::Fr(1.0)), table::col(t(Key::NavAnchoring), table::Col::Auto { min: STATE_W, max: STATE_MAX_W }), table::col(t(Key::U4RecordFirstAt), table::Col::Px(DATE_W))];
            let empty = self.seen().works_empty(view.0);
            open = listed_table(ui, "works", table::Spec::new(&cols, generation).head(true).empty(empty), &view.1);
        });
        self.ux.search.insert("works", query);
        self.ux.range.insert("works", range);
        if let Some(path) = new_record {
            self.u3_new_anchor_open();
            self.take_for_record(vec![path], now);
        }
        if let Some(id) = open {
            self.push(Route::Work(id), now);
        }
    }

    pub(super) fn works_pending(&mut self, ui: &mut egui::Ui, now: f64) {
        self.ensure_rows(now);
        let mut query = self.ux.search.get("queue").cloned().unwrap_or_default();
        let mut open: Option<String> = None;
        let mut send_all = false;
        let mut sync = false;
        stagger(ui, 0, |ui| {
            let w = ui.available_width();
            input::search(ui, &mut query, t(Key::SearchQueue), w);
        });
        let (listed, generation) = kept(ui.ctx(), self.shell.moved, "queue", &query, || {
            pending_listed(self.seen().pending(&query))
        });
        stagger(ui, 1, |ui| {
            let cols = [table::SEQ, table::TYPE, table::col("", table::Col::Fr(1.0)), table::col("", table::Col::Px(DATE_W)), table::MARK];
            let empty = self.seen().pending_empty();
            open = listed_table(ui, "queue", table::Spec::new(&cols, generation).empty(empty), &listed);
        });
        let mut copied = None;
        stagger(ui, 2, |ui| {
            card::section(ui, t(Key::U3BatchLabel), "", |ui| {
                card::form(ui, |ui, f| {
                    let say = self.seen().batch_said();
                    if f.act(ui, &say, "", key::Key::new(t(Key::U3SendAll), Role::Guide).enabled(self.send_all_ready())).clicked() {
                        send_all = true;
                    }
                    copied = self.last_batch_rows(ui, f);
                    sync = f.act(ui, t(Key::NavRefresh), "", key::Key::new(t(Key::NavRefresh), Role::Secondary)).clicked();
                });
            });
        });
        tell_copied(ui.ctx(), copied);
        if let Some(said) = self.seen().no_node() {
            states::okline(ui, Mark::Warn, &said);
        }
        self.ux.search.insert("queue", query);
        if sync {
            self.refresh_chain(now);
        }
        if send_all {
            self.send_all_unanchored(now);
        }
        if let Some(id) = open {
            self.push(Route::Pending(id), now);
        }
    }

    pub(super) fn work_detail(&mut self, ui: &mut egui::Ui, id: &str, now: f64) {
        self.ensure_rows(now);
        let Some(w) = self.work_lines_kept(ui.ctx()).iter().find(|w| w.id.eq_ignore_ascii_case(id)).cloned() else {
            states::empty(ui, Glyph::File, t(if self.shell.rows.is_some() { Key::DetailGone } else { Key::WbNotRead }));
            return;
        };
        let mut confirm: Option<U3Confirm> = None;
        let mut send_this = false;
        let mut grant = false;
        let mut kit = false;
        let files = self.files_of(&w.id, now);
        let d = self.seen().work(&w, &files);
        stagger(ui, 0, |ui| detail_hero(ui, &d));
        if let Some(n) = &d.note {
            stagger(ui, 1, |ui| states::note_box(ui, n));
        }
        stagger(ui, 2, |ui| {
            card::section(ui, t(Key::BasicInfo), "", |ui| {
                card::form(ui, |ui, f| detail_basics(ui, f, &d));
            });
        });
        if w.lamp == crate::ledgerx::Lamp::Submitted {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
        }
        if let Some(offer) = &d.acts {
            stagger(ui, 3, |ui| {
                let hit = detail_acts(ui, offer);
                send_this |= hit.send.is_some();
                grant = hit.grant;
                kit = hit.kit;
            });
        }
        stagger(ui, 4, |ui| details_card(ui, "work-details", &d.details));
        if d.delete {
            stagger(ui, 5, |ui| {
                card::form(ui, |ui, f| {
                    if f.danger(ui, t(Key::V2DeleteWork)).clicked() {
                        confirm = Some(U3Confirm::Retract { subject: w.id.clone() });
                    }
                });
            });
        }
        if grant {
            self.typed.g_work = w.work.clone();
            self.typed.g_history = w.id.clone();
            self.go(Place::View(crate::nav::View::Grants, crate::nav::tab::GRANTS_NEW), now);
        }
        if kit {
            self.typed.pick_ids = w.id.to_ascii_lowercase();
            self.typed.pick_from.clear();
            self.typed.pick_to.clear();
            self.push(Route::Kit, now);
        }
        if let Some(cf) = confirm {
            self.u3_open_confirm(cf);
        }
        if send_this {
            self.send_this(w.id.clone(), now);
        }
    }

    pub(super) fn pending_detail(&mut self, ui: &mut egui::Ui, id: &str, now: f64) {
        self.ensure_rows(now);
        let Some(q) = self.shell.queue.items.iter().find(|q| q.id.eq_ignore_ascii_case(id)).cloned() else {
            self.entry_detail(ui, id, now);
            return;
        };
        let d = self.seen().waiting(&q);
        let mut send_this = false;
        stagger(ui, 0, |ui| detail_hero(ui, &d));
        stagger(ui, 1, |ui| {
            card::section(ui, t(Key::BasicInfo), "", |ui| {
                card::form(ui, |ui, f| {
                    detail_basics(ui, f, &d);
                    let Some(w) = &d.queued else { return };
                    let _ = f.info(ui, t(Key::U3QueuedAt), card::Show::Mono(&w.at));
                    match &w.with {
                        Some(with) => {
                            if f.act(ui, t(Key::U3SendsWith), with, key::Key::new(t(Key::U3SendNow), Role::Guide)).clicked() {
                                send_this = true;
                            }
                        }
                        None => {
                            let _ = f.info(ui, t(Key::U3SendsWith), card::Show::Text(t(Key::U3Submitted)));
                        }
                    }
                });
            });
        });
        stagger(ui, 3, |ui| details_card(ui, "pending-details", &d.details));
        if send_this {
            self.send_this(q.id.clone(), now);
        }
    }
}

fn works_listed(works: shown::Works) -> (bool, Listed) {
    let listed = works
        .rows
        .into_iter()
        .map(|w| {
            let row = table::Row {
                cells: vec![table::Cell::Text(w.name), if w.live { table::Cell::PillLive(w.word, w.tone) } else { table::Cell::Pill(w.word, w.tone) }, table::Cell::Mono(w.first)],
                click: true,
                gone: w.gone,
                on: false,
            };
            (row, w.id)
        })
        .collect();
    (works.none, listed)
}

fn pending_listed(rows: Vec<shown::PendingRow>) -> Listed {
    rows.into_iter()
        .map(|r| {
            let row = table::Row {
                cells: vec![r.seq.map(table::Cell::Seq).unwrap_or(table::Cell::Empty), table::Cell::Tag(r.tag), table::Cell::Text(r.summary), table::Cell::Mono(r.at), table::Cell::Mark(lamp_mark(r.lamp))],
                click: true,
                gone: false,
                on: false,
            };
            (row, r.id)
        })
        .collect()
}

pub(super) fn detail_hero(ui: &mut egui::Ui, d: &Detail) {
    let (words, tone, live) = d.pill.clone();
    card::hero(ui, &d.title, &d.sub, d.gone, &[card::HeroPill { words, tone, live }]);
}

pub(super) fn detail_basics(ui: &mut egui::Ui, f: &mut card::Form, d: &Detail) {
    anchor_rows(ui, f, &d.anchoring);
    if let Some(no) = &d.no {
        let _ = f.info(ui, t(Key::V2RecordNo), card::Show::Mono(no));
    }
    if !d.files.is_empty() {
        let _ = f.info(ui, t(Key::U3File), card::Show::Text(&d.files));
    }
}

#[derive(Default)]
pub(super) struct DetailHit {
    pub(super) send: Option<usize>,
    pub(super) queue: bool,
    pub(super) kit: bool,
    pub(super) grant: bool,
    pub(super) annotate: bool,
}

pub(super) fn detail_acts(ui: &mut egui::Ui, a: &DetailActs) -> DetailHit {
    let mut hit = DetailHit::default();
    if a.chain.is_none() && !a.kit && a.grant.is_none() && !a.annotate {
        return hit;
    }
    card::section(ui, t(Key::RecordActs), "", |ui| {
        card::form(ui, |ui, f| {
            match a.chain {
                Some(Some(n)) => {
                    if f.go(ui, t(Key::U3SendNow), "", true, "").clicked() {
                        hit.send = Some(n);
                    }
                }
                Some(None) => hit.queue = f.go(ui, t(Key::U3QueueIt), "", true, "").clicked(),
                None => {}
            }
            if let Some((on, why, word)) = a.grant {
                hit.grant = f.go(ui, t(word), "", on, why).clicked();
            }
            if a.kit {
                hit.kit = f.go(ui, t(Key::U3UseForKit), "", true, "").clicked();
            }
            if a.annotate {
                hit.annotate = f.go(ui, t(Key::U3AnnotateGo), "", true, "").clicked();
            }
        });
    });
    hit
}

pub(super) fn anchor_rows(ui: &mut egui::Ui, f: &mut card::Form, a: &Anchoring) {
    match a {
        Anchoring::At(when) => {
            let _ = f.line(ui, None, t(Key::NavAnchoring), "", false, false, c(C::Ink), |ui| {
                ui.label(egui::RichText::new(when).font(Type::MonoSmall.font()).color(c(C::Ink)));
                mark::mark(ui, Mark::Ok);
            });
        }
        Anchoring::Not { word, tone, why, first } => {
            let _ = f.info(ui, t(Key::NavAnchoring), card::Show::Pill(word, *tone));
            if let Some(why) = why {
                let _ = f.info(ui, t(Key::U3NoEstimateWhy), card::Show::Text(why));
            }
            if let Some(first) = first {
                let _ = f.info(ui, t(Key::U4RecordFirstAt), card::Show::Mono(first));
            }
        }
    }
}
