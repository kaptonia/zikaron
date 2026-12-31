use super::*;
use crate::shown::home::Tile;

const TOP_H: f32 = 150.0;

const GRANTEE_TOP_H: f32 = 110.0;

fn home_pair(ui: &mut egui::Ui, draw: impl FnMut(&mut egui::Ui, card::Side)) {
    let w = ui.available_width();
    let first = ((w - tk::CARD_GAP) * 1.25 / 2.25).floor();
    card::form_and_result(ui, first, HOME_PAIR_MIN, draw);
}

const HOME_PAIR_MIN: f32 = 270.0;

const TILE_H: f32 = 122.0;

pub(super) fn tiles_close_up(ui: &mut egui::Ui) {
    ui.add_space(tk::CARD_GAP - ui.spacing().item_spacing.y);
}

fn home_tile(ui: &mut egui::Ui, tile: &card::Tile) -> egui::Response {
    const PAD: egui::Vec2 = egui::vec2(20.0, 18.0);
    const FIG_LINE: f32 = 28.0;
    let w = ui.available_width();
    let content = Type::Small.line() + 6.0 + FIG_LINE + if tile.sub.is_empty() { 0.0 } else { 6.0 + Type::Small.line() };
    let h = (content + PAD.y * 2.0).max(TILE_H).max(zikaron_ui::grid::cell_height(ui));
    let sense = if tile.clickable { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), sense);
    let st = motion::states(ui.ctx(), resp.id, resp.hovered(), resp.is_pointer_button_down_on(), resp.has_focus(), tile.clickable);
    let lift = if tile.clickable { st.hover } else { 0.0 };
    let press = 1.0 - 0.01 * if tile.clickable { st.press } else { 0.0 };
    let r = paint::scaled(rect.translate(egui::vec2(0.0, -lift)), press);
    let p = ui.painter();
    zikaron_ui::material::paint(p, r, tk::Radius::Card, zikaron_ui::material::Level::Card, lift);
    let inner = r.shrink2(PAD);
    let y0 = inner.top() + ((inner.height() - content) / 2.0).max(0.0);
    let title = width::elide_to(ui, tile.title, Type::Small.font(), inner.width());
    p.text(egui::pos2(inner.left(), y0), egui::Align2::LEFT_TOP, &title, Type::Small.font(), c(C::Ink2));
    let fy = y0 + Type::Small.line() + 6.0;
    let mut x = inner.left();
    if let Some(m) = tile.mark {
        mark::paint_mark(ui.ctx(), p, egui::pos2(x + 9.0, fy + FIG_LINE / 2.0), m, tk::MARK);
        x += 18.0 + 8.0;
    }
    let font = if tile.mono_figure { Type::Mono.font() } else { Type::Figure.font() };
    let fit = width::elide_to(ui, tile.figure, font.clone(), (inner.right() - x).max(0.0));
    let line = egui::Rect::from_min_max(egui::pos2(x, fy), egui::pos2(inner.right(), fy + FIG_LINE));
    paint::rolling(ui, resp.id.with("figure"), line, &fit, font, tile.figure_colour.unwrap_or(c(C::Ink)));
    if !tile.sub.is_empty() {
        let fit = width::elide_to(ui, tile.sub, Type::Small.font(), inner.width());
        p.text(egui::pos2(inner.left(), fy + FIG_LINE + 6.0), egui::Align2::LEFT_TOP, fit, Type::Small.font(), c(C::Ink3));
    }
    zikaron_ui::probe::tile(ui.ctx(), rect, title == tile.title);
    if tile.clickable {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

fn tile_of<'a>(title: &'a str, x: &'a Tile) -> card::Tile<'a> {
    card::Tile { title, figure: &x.figure, mark: x.mark, figure_colour: x.red.then(|| c(C::BadInk)), sub: &x.sub, mono_figure: false, clickable: true }
}

fn recent_listed(rows: Vec<crate::shown::ledger::EntryRow>, at: Option<u64>) -> Listed {
    rows.into_iter()
        .map(|r| {
            let (tone, live) = lamp_pill(r.lamp);
            let words = lamp_label(r.lamp, false, at);
            let cells = vec![table::Cell::Seq(r.seq), table::Cell::Tag(r.tag.to_string()), table::Cell::Text(r.summary), if live { table::Cell::PillLive(words, tone) } else { table::Cell::Pill(words, tone) }];
            (table::Row { cells, click: true, gone: r.struck, on: false }, r.id)
        })
        .collect()
}

impl Win {
    pub(super) fn page_home(&mut self, ui: &mut egui::Ui, now: f64) {
        self.home_fetch(ui, now);
        match self.shell.settings.role {
            crate::roles::Role::Author => self.home_author(ui, now),
            crate::roles::Role::Grantee => self.home_grantee(ui, now),
        }
    }

    fn home_fetch(&mut self, ui: &mut egui::Ui, now: f64) {
        let Some(said) = self.seen().fetch_said() else { return };
        let go = states::banner(ui, states::Banner::Bad, t(Key::FetchCardTitle), |ui| key::key(ui, t(Key::DoFetchLedger), Role::Secondary, true).clicked());
        zikaron_ui::callout::callout(ui, &said);
        if go {
            self.go(Place::Settings(Section::Data), now);
        }
    }

    fn home_author(&mut self, ui: &mut egui::Ui, now: f64) {
        self.ensure_rows(now);
        self.ensure_grants(now);
        let mut to: Option<Place> = None;
        let mut entry: Option<String> = None;
        let mut new_record: Option<String> = None;
        let mut send: Option<usize> = None;
        let mut open_audit = false;
        stagger(ui, 0, |ui| {
            home_pair(ui, |ui, side| match side {
                card::Side::Main => {
                    let d = drop::zone(ui, "home-drop", Some(Glyph::Inbox), &[t(Key::WbDropTitle), t(Key::DropClickAny)], None, TOP_H, drop::Shape::Column, true);
                    new_record = self.drop_or_pick(ui.ctx(), "home-drop-1", &d, crate::platform::Pick::FileOrFolder, now);
                }
                card::Side::Side => {
                    if let Some(n) = self.send_card(ui) {
                        send = Some(n);
                    }
                }
            });
        });
        let works = self.work_lines_kept(ui.ctx());
        let a = self.seen().author(&works);
        tiles_close_up(ui);
        stagger(ui, 1, |ui| {
            card::grid3(ui, "home-tiles", 3, |ui, i| {
                let tile = match i {
                    0 => tile_of(t(Key::WbAudit), &a.ledger),
                    1 => tile_of(t(Key::NavWorksView), &a.works),
                    _ => tile_of(t(Key::WbExpiring), &a.expiring),
                };
                if home_tile(ui, &tile).clicked() {
                    match i {
                        0 => {
                            open_audit = true;
                            to = Some(Place::View(crate::nav::View::Log, 0));
                        }
                        1 => to = Some(Place::View(crate::nav::View::Works, crate::nav::tab::WORKS_ALL)),
                        _ => to = Some(Place::View(crate::nav::View::Grants, crate::nav::tab::GRANTS_LIST)),
                    }
                }
            });
        });
        stagger(ui, 2, |ui| {
            card::section(ui, t(Key::U4Recent), "", |ui| {
                let at = self.seen().remembered_at();
                let (listed, generation) = kept(ui.ctx(), self.shell.moved, "home-recent", at, || recent_listed(self.seen().recent_entries(), at));
                let cols = [table::SEQ, table::TYPE, table::col("", table::Col::Fr(1.0)), table::col_r("", table::Col::Auto { min: 110.0, max: works::STATE_MAX_W })];
                let empty = self.seen().recent_empty();
                entry = listed_table(ui, "home-recent", table::Spec::new(&cols, generation).empty(empty), &listed);
            });
        });
        if let Some(path) = new_record {
            self.u3_new_anchor_open();
            self.take_for_record(vec![path], now);
        }
        if send.is_some() {
            self.send_all_unanchored(now);
        }
        if let Some(p) = to {
            self.go(p, now);
            if open_audit {
                self.ux.u3.audit_open = true;
            }
        }
        if let Some(id) = entry {
            self.go(Place::View(crate::nav::View::Log, 0), now);
            self.push(Route::Entry(id), now);
        }
    }

    fn send_card(&mut self, ui: &mut egui::Ui) -> Option<usize> {
        let x = self.seen().send_card();
        let foot = Some((x.foot.0, x.foot.1.as_str()));
        let ctx = ui.ctx().clone();
        let clicked = mark::item(&ctx, ("home-send", self.home_at()), || zikaron_ui::figcard::figure_card(ui, t(Key::ItemUnanchored), &x.figure, foot, TOP_H, x.can())).clicked();
        (x.can() && clicked).then_some(x.sendable)
    }

    fn home_grantee(&mut self, ui: &mut egui::Ui, now: f64) {
        let mut to: Option<Place> = None;
        let mut check = false;
        let mut held: Option<String> = None;
        self.ensure_held(now);
        let mut card_h = GRANTEE_TOP_H;
        stagger(ui, 0, |ui| {
            home_pair(ui, |ui, side| match side {
                card::Side::Main => {
                    let (can, phase) = (!self.typed.ck_typed.trim().is_empty(), self.phase_of(crate::task::Kind::Check));
                    let top = ui.cursor().min.y;
                    fields::card(ui, |ui, st| {
                        st.field(ui, t(Key::WbCheckTitle), None, None, |ui, _| input::area_hint(ui, &mut self.typed.ck_typed, 2, t(Key::WbCheckHint)));
                        st.foot(ui, |ui| check |= key::show(ui, key::Key::new(t(Key::DoCheck), Role::Primary).enabled(can).phase(phase).why(if can { "" } else { t(Key::U3CheckNotYet) })).clicked());
                    });
                    card_h = (ui.min_rect().bottom() - top).max(GRANTEE_TOP_H);
                }
                card::Side::Side => {
                    let d = drop::zone(ui, "home-verify", Some(Glyph::Inbox), &[t(Key::WbVerifyDrop), t(Key::DropClickAny)], None, card_h, drop::Shape::Column, true);
                    if let Some(first) = self.drop_or_pick(ui.ctx(), "home-drop-2", &d, crate::platform::Pick::FileOrFolder, now) {
                        self.typed.vf_path = first;
                        self.ux.u4.verify_autorun = true;
                        to = Some(Place::View(crate::nav::View::Verify, crate::nav::tab::VERIFY_WORK));
                    }
                }
            });
        });
        let g = self.seen().grantee();
        tiles_close_up(ui);
        stagger(ui, 1, |ui| {
            card::grid3(ui, "home-tiles", 3, |ui, i| {
                let tile = match i {
                    0 => tile_of(t(Key::WbVault), &g.need),
                    1 => tile_of(t(Key::U4HeldLive), &g.live),
                    _ => tile_of(t(Key::PageDelivery), &g.received),
                };
                if home_tile(ui, &tile).clicked() {
                    to = Some(match i {
                        0 | 1 => Place::View(crate::nav::View::MyGrants, 0),
                        _ => Place::View(crate::nav::View::Verify, crate::nav::tab::VERIFY_CHECK),
                    });
                }
            });
        });
        let (recent, recent_gen) = kept(ui.ctx(), self.shell.moved, "home-recent-g", (), || self.seen().recent_held());
        stagger(ui, 2, |ui| {
            card::section(ui, t(Key::U4Recent), "", |ui| {
                let cols = [table::MARK, table::col("", table::Col::Fr(1.0)), table::CHEV];
                let r = |i: usize| {
                    let r = &recent[i];
                    table::Row { cells: vec![table::Cell::Mark(r.mark), table::Cell::Text(r.said.clone()), table::Cell::Chev], click: true, gone: false, on: false }
                };
                if let Some(i) = table::table_with(ui, "home-recent-g", table::Spec::new(&cols, recent_gen).empty(t(Key::U4RecentNone)), recent.len(), &r).clicked {
                    if let Some(r) = recent.get(i) {
                        to = Some(r.to);
                        held = r.held.clone();
                    }
                }
            });
        });
        if check {
            self.start_check(now);
            to = Some(Place::View(crate::nav::View::Verify, crate::nav::tab::VERIFY_CHECK));
        }
        if let Some(p) = to {
            self.go(p, now);
            if let Some(g) = held {
                self.push(Route::Held(g), now);
            }
        }
    }
}
