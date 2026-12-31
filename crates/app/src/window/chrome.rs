use super::*;
use zikaron_ui::nav::{self as shell_nav, Pages};

type P = <Win as Pages>::Place;
type R = <Win as Pages>::Route;

impl Win {
    pub(super) fn hist(&mut self) -> &zikaron_ui::nav::History<R> {
        shell_nav::hist(self)
    }

    pub(super) fn route(&mut self) -> R {
        shell_nav::route(self)
    }

    pub(super) fn push(&mut self, r: R, now: f64) {
        shell_nav::push(self, r, now);
    }

    pub(super) fn back(&mut self, now: f64) {
        shell_nav::back(self, now);
    }

    pub(super) fn fwd(&mut self, now: f64) {
        shell_nav::fwd(self, now);
    }

    pub(super) fn seg_tab(&mut self, place: P, now: f64) {
        shell_nav::seg_tab(self, place, now);
    }

    pub(super) fn rail_to(&mut self, place: P, now: f64) {
        let stack = self.stack_of(place);
        if stack != self.ux.nav.stack {
            if let Some(left) = self.ux.nav.hist.remove(&stack) {
                let root = self.root(self.root_of(stack));
                if left.cur != root {
                    self.ux.nav.hist.insert(stack, zikaron_ui::nav::History { back: Vec::new(), cur: root, fwd: vec![left.cur] });
                }
            }
        }
        shell_nav::rail_to(self, place, now);
    }

    pub(super) fn rail_shown(&self) -> bool {
        !self.shell.vault.gate_up() && self.ux.wizard.is_none()
    }

    pub(super) fn chrome(&mut self, ui: &mut egui::Ui, now: f64) {
        let ctx = &ui.ctx().clone();
        self.ux.now = now;
        if self.ux.nav.place.is_none() {
            let start = self.ux.nav.hist.get(&self.ux.nav.stack).map(|h| h.bottom().clone());
            match start.and_then(|r| self.root_place(&r)) {
                Some(p) => self.ux.nav.place = Some(p),
                None => {
                    let h = self.history_of(self.start_place());
                    self.ux.nav.land(h);
                    let bottom = self.hist().bottom().clone();
                    if let Some(p) = self.root_place(&bottom) {
                        self.ux.nav.place = Some(p);
                    }
                }
            }
        }
        self.settle_seat();
        let here = self.shell.home.as_ref().map(|h| h.root().to_path_buf());
        if self.ux.lang_for.as_ref() != Some(&here) && (here.is_some() || self.ux.lang_for.is_none()) {
            self.ux.lang_for = Some(here);
            let was = super::common::spoken();
            if let Some(l) = self.shell.speaks() {
                if l != crate::lang::lang() {
                    crate::lang::set(l);
                }
            }
            crate::when::set(crate::when::chosen(self.shell.settings.zone));
            if super::common::spoken() != was {
                self.shell.moved += 1;
            }
        }
        self.follow_page(now);
        let absent = self.shell.vault.absent();
        if self.ux.vault_absent == Some(false) && absent {
            self.ux.wizard_asked = false;
        }
        self.ux.vault_absent = Some(absent);
        let gate = self.shell.vault.gate_up();
        if !self.ux.wizard_asked && !gate {
            self.ux.wizard_asked = true;
            self.wizard_by_itself();
        }
        if self.rail_shown() {
            self.chrome_rail(ui, now);
        }
        self.ux.page_drops = false;
        self.chrome_page(ui, now);
        if self.ux.wizard.is_some() && !gate {
            self.wizard_layer(ctx, now);
        } else {
            zikaron_ui::covers::gone(ctx, "wizard");
        }
        self.gate(ctx, now);
        self.sheets(ctx, now);
        self.whole_drop(ctx, now);
    }

    fn chrome_rail(&mut self, ui: &mut egui::Ui, now: f64) {
        let ctx = &ui.ctx().clone();
        let role = self.shell.settings.role;
        let in_settings = self.ux.nav.stack == self.stack_of(self.settings_place());
        let mut picked: Option<P> = None;
        let mut lock = false;
        let mut switch = false;
        let mut settings = false;
        let mut chip: Option<egui::Rect> = None;
        let mut status = rail::Status::default();
        let (words, voice, progress, sync) = self.status_say();
        let pin_set = !self.shell.vault.absent();
        let (id_name, id_kind) = self.id_chip_words();
        let panel = egui::Panel::left("rail")
            .exact_size(tk::RAIL_W)
            .resizable(false)
            .show_separator_line(false)
            .frame(rail::panel_frame())
            .show_inside(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                #[cfg(target_os = "macos")]
                {
                    let full = ui.max_rect();
                    let grip = egui::Rect::from_min_max(egui::pos2(full.left() - tk::RAIL_PAD, full.top() - tk::RAIL_TOP), egui::pos2(full.right() + tk::RAIL_PAD, full.top()));
                    grip_acts(ctx, &ui.interact(grip, ui.id().with("rail-grip"), egui::Sense::click_and_drag()));
                }
                let r = rail::id_chip(ui, &id_name, &id_kind);
                if r.clicked() {
                    menu::toggle(ctx, egui::Id::new("zikaron-id-menu"));
                }
                chip = Some(r.rect);
                let cur = usize::from(self.shell.seat_wish.unwrap_or(role) == crate::roles::Role::Grantee);
                if rail::seat(ui, [t(Key::IdSeatAuthor), t(Key::IdSeatGrantee)], cur).is_some() {
                    switch = true;
                }
                let foot_h = tk::RAIL_ITEM_H * if pin_set { 2.0 } else { 1.0 } + 2.0 + 13.0 + 32.0;
                let list_h = (ui.available_height() - foot_h).max(tk::RAIL_ITEM_H);
                picked = shell_nav::rail_list(ui, &*self, list_h);
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    status = rail::status(ui, &words, voice, progress, sync, t(Key::NavRefresh));
                    if pin_set && rail::foot_item(ui, Glyph::Lock, t(Key::NavLock), false, "\u{2318}L").clicked() {
                        lock = true;
                    }
                    if rail::foot_item(ui, Glyph::Gear, t(Key::NavSettings), in_settings, "").clicked() {
                        settings = true;
                    }
                    rail::foot_rule(ui);
                });
            });
        rail::edge(ctx, panel.response.rect);
        if let Some(r) = chip {
            self.id_menu(ctx, r, panel.response.rect, now);
        }
        if lock {
            self.lock_now(now);
        }
        if switch {
            self.act(Action::SwitchRole { to: self.shell.other_role() }, now);
            shell_nav::home(self, motion::Entry::Root, now);
        }
        if status.sync_clicked {
            self.refresh_chain(now);
        }
        if status.line_clicked {
            if let Some(a) = self.running_task() {
                self.view_task(a.kind as u64, now);
            }
        }
        if settings {
            self.rail_to(self.settings_place(), now);
        }
        if let Some(p) = picked {
            self.rail_to(p, now);
        }
    }

    pub(super) fn lock_now(&mut self, now: f64) {
        self.act(Action::Lock, now);
        self.ux.gate_clear();
        self.sheets_clear();
        self.ux.reroot = Default::default();
    }

    fn id_chip_words(&self) -> (String, String) {
        self.seen().me()
    }

    fn id_menu(&mut self, ctx: &egui::Context, anchor: egui::Rect, rail: egui::Rect, now: f64) {
        let id = egui::Id::new("zikaron-id-menu");
        if !menu::is_open(ctx, id) {
            return;
        }
        let rows: Vec<crate::identity::Row> = self.shell.identities.as_ref().map(|r| r.rows.clone()).unwrap_or_default();
        let current = self.shell.identities.as_ref().and_then(|r| r.now().map(|(x, _)| x.id.clone()));
        let primary = self.shell.primary.as_ref().map(|(p, _)| p.clone());
        let min_w = (rail.width() - 2.0 * (anchor.left() - rail.left()).max(0.0) - 10.0).max(120.0);
        let names: Vec<String> = rows.iter().map(|r| elide_in(ctx, &super::identity::id_name(r), Type::Key.font(), min_w - 24.0)).collect();
        let tags: Vec<Vec<&str>> = rows
            .iter()
            .map(|r| {
                let mut v = Vec::new();
                if primary.as_deref().map(|p| p.eq_ignore_ascii_case(&r.id)).unwrap_or(false) {
                    v.push(t(Key::IdPrimaryTag));
                }
                if current.as_deref() == Some(r.id.as_str()) {
                    v.push(t(Key::IdIsCurrent));
                }
                v.extend(self.own_tag(r));
                v
            })
            .collect();
        let mut items: Vec<menu::Item> = vec![menu::Item::Head(t(Key::IdSwitchTitle))];
        for (i, r) in rows.iter().enumerate() {
            items.push(menu::Item::Who(menu::Who { name: &names[i], kind: t(id_kind_key(r.kind())), tags: &tags[i], current: current.as_deref() == Some(r.id.as_str()) }));
        }
        items.push(menu::Item::Sep);
        items.push(menu::row(t(Key::IdNewTitle)));
        items.push(menu::row(t(Key::IdImportTitle)));
        items.push(menu::Item::Sep);
        items.push(menu::row(t(Key::SetKeys)));
        if let Some(i) = menu::show(ctx, id, anchor, true, min_w, &items) {
            let n = rows.len();
            if i >= 1 && i <= n {
                let r = &rows[i - 1];
                if !matches!(self.act(Action::SwitchIdentity { id: r.id.clone() }, now), Applied::IdentityKept { .. }) {
                    shell_nav::home(self, motion::Entry::Fade, now);
                }
            } else if i == n + 2 {
                self.id_layer_open(IdModal::New);
                self.act(Action::NewIdentity, now);
            } else if i == n + 3 {
                self.id_layer_open(IdModal::Import);
            } else if i == n + 5 {
                self.go(self.keys_place(), now);
            }
        }
    }

    fn status_say(&mut self) -> (String, rail::Voice, Option<Option<f32>>, rail::Sync) {
        let sync = if !self.beat.syncing.is_empty() {
            rail::Sync::Busy
        } else if let Some(at) = self.beat.synced_at {
            rail::Sync::Done { at }
        } else {
            rail::Sync::Idle
        };
        let head = self.running_task();
        let others: Vec<crate::task::Kind> = head.map(|a| self.ux.asked.iter().filter(|x| x.rail && x.kind != a.kind && self.shell.tasks.in_flight(x.kind)).map(|x| x.kind).collect()).unwrap_or_default();
        let own = self.own_working();
        let own_kinds: Vec<Option<crate::task::Kind>> = own.iter().map(|(_, k)| *k).collect();
        let said = match (doing_now(head.map(|a| a.kind), &others, &own_kinds), head) {
            (Some((Doing::Family, n)), Some(a)) => Some((t(a.word).to_string(), Some(a.kind), n)),
            (Some((Doing::Own(i), n)), _) => own.get(i).map(|(word, k)| (word.clone(), *k, n)),
            _ => None,
        };
        if let Some((name, kind, n)) = said {
            return (crate::shown::home::doing_said(&name, n), rail::Voice::Task, Some(kind.and_then(crate::task::stage).and_then(|s| s.frac())), sync);
        }
        if !self.beat.syncing.is_empty() {
            return (t(Key::NavReading).to_string(), rail::Voice::Quiet, None, sync);
        }
        if self.shell.status.is_some() {
            return (t(Key::NavReadFailed).to_string(), rail::Voice::Bad, None, sync);
        }
        (self.seen().read_said(self.ux.now), rail::Voice::Quiet, None, sync)
    }

    pub(super) fn status_reports(&self, k: crate::task::Kind) -> bool {
        task_long(k) && self.rail_shown()
    }

    pub(super) fn running_task(&self) -> Option<super::Asked> {
        self.ux.asked.iter().rev().find(|a| a.rail && self.shell.tasks.in_flight(a.kind) && task_long(a.kind)).copied()
    }

    pub(super) fn task_away(&self, k: crate::task::Kind) -> bool {
        match self.ux.origin.iter().find(|(x, _, _)| *x == k) {
            Some((_, stack, h)) => self.ux.nav.stack != *stack || self.ux.nav.hist.get(stack).map(|now| now.cur != h.cur).unwrap_or(true),
            None => false,
        }
    }

    pub(super) fn view_task(&mut self, tag: u64, now: f64) {
        let Some((_, stack, h)) = self.ux.origin.iter().find(|(x, _, _)| *x as u64 == tag).cloned() else { return };
        self.ux.nav.land((stack, h));
        shell_nav::entered(self, motion::Entry::Root, now);
    }

    pub(super) fn refresh_chain(&mut self, now: f64) {
        if self.shell.endpoints.is_empty() {
            self.say_line(Some(said::no_nodes()), now);
            return;
        }
        let mut wants = vec![Action::ReadChain];
        match self.shell.settings.role {
            crate::roles::Role::Author => {
                if self.shell.rooted {
                    wants.push(Action::Audit);
                }
            }
            crate::roles::Role::Grantee => wants.push(Action::ReviewVault),
        }
        self.beat.syncing.clear();
        self.beat.synced_at = None;
        for a in wants {
            match apply(&mut self.shell, a) {
                Applied::Started(k) => self.beat.syncing.push(k),
                Applied::Refused(k) => self.say_line(Some(said::in_flight(self.word_of(k))), now),
                Applied::Trouble(f) if crate::watchx::is_network(&f) => self.say_fault(&f, now),
                _ => {}
            }
        }
    }

    pub(super) fn sync_landed(&mut self, landed: &[crate::task::Outcome], now: f64) {
        if self.beat.syncing.is_empty() {
            return;
        }
        for o in landed {
            if self.beat.syncing.contains(&o.kind) {
                self.beat.syncing.retain(|k| *k != o.kind);
                self.beat.sync_said.push(o.result.clone());
            }
        }
        if !self.beat.syncing.is_empty() {
            return;
        }
        let results = std::mem::take(&mut self.beat.sync_said);
        let (words, fine) = said::synced(&self.shell, results);
        if fine {
            self.beat.synced_at = Some(now);
        }
        match words {
            said::Synced::Fault(f) => self.say_fault(&f, now),
            said::Synced::Line(l) => self.say_line(Some(l), now),
        }
    }

    fn chrome_page(&mut self, ui: &mut egui::Ui, now: f64) {
        let ctx = &ui.ctx().clone();
        let covered = !self.rail_shown();
        let frame = if covered { egui::Frame::NONE } else { rail::page_frame() };
        egui::CentralPanel::default().frame(frame).show_inside(ui, |ui| {
            if covered {
                return;
            }
            let full = ui.max_rect();
            let grip = egui::Rect::from_min_size(full.min, egui::vec2(full.width(), 10.0));
            grip_acts(ctx, &ui.interact(grip, ui.id().with("page-grip"), egui::Sense::click_and_drag()));
            shell_nav::page_area(ui, self, (t(Key::NavBack), t(Key::NavFwd)), now);
        });
    }

    pub(super) fn shortcuts(&mut self, ctx: &egui::Context, now: f64) {
        if !self.rail_keys_live(ctx) {
            return;
        }
        let pressed = |k: egui::Key| chord(ctx, k);
        if pressed(egui::Key::OpenBracket) {
            self.back(now);
        }
        if pressed(egui::Key::CloseBracket) {
            self.fwd(now);
        }
        if pressed(egui::Key::Comma) {
            self.rail_to(self.settings_place(), now);
        }
        if !self.shell.vault.absent() && pressed(egui::Key::L) {
            self.lock_now(now);
        }
        let items: Vec<P> = self.rail().iter().flat_map(|g| g.items.iter().map(|i| i.place)).collect();
        let keys = [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3, egui::Key::Num4, egui::Key::Num5, egui::Key::Num6];
        for (i, k) in keys.iter().enumerate() {
            if pressed(*k) {
                if let Some(p) = items.get(i) {
                    self.rail_to(*p, now);
                }
            }
        }
    }

    fn page_takes_drops(&mut self) -> bool {
        self.ux.page_drops
    }

    pub(super) fn takes_drops(&mut self) {
        self.ux.page_drops = true;
    }

    fn whole_drop(&mut self, ctx: &egui::Context, now: f64) {
        let open = self.rail_shown() && !self.any_sheet() && !self.page_takes_drops();
        let author = self.shell.settings.role == crate::roles::Role::Author;
        let (title, note) = if author { (t(Key::V2NewAnchor), t(Key::U3DropTitle)) } else { (t(Key::V2TabVerifyWork), t(Key::KitvDrop)) };
        drop::veil(ctx, open && drop::dragging(ctx), title, note);
        let got = drop::take_dropped(ctx);
        if !open {
            if !got.is_empty() && self.rail_shown() {
                if self.any_sheet() {
                    self.toasts.say(t(Key::DropCloseSheet), Tone::Bad, now);
                } else {
                    let to = t(if author { Key::NavWorksView } else { Key::V2TabVerifyWork });
                    self.toasts.say(fill1(Key::DropElsewhere, to), Tone::Bad, now);
                }
            }
            return;
        }
        match got.as_slice() {
            [] => {}
            [one] => {
                if author {
                    self.u3_new_anchor_open();
                    self.take_for_record(vec![one.clone()], now);
                } else {
                    self.typed.vf_path = one.clone();
                    self.ux.u4.verify_autorun = true;
                    self.go(self.record_check_place(), now);
                }
            }
            _ => self.toasts.say(t(Key::U3OneAtATime), Tone::Bad, now),
        }
    }
}

pub(super) fn stagger<Out>(ui: &mut egui::Ui, i: usize, add: impl FnOnce(&mut egui::Ui) -> Out) -> Out {
    let key = shell_nav::entry_key(ui.ctx());
    motion::stagger(ui, egui::Id::new(("zikaron-stagger", i)), key, i, add)
}

pub(super) fn tab_body<Out>(ui: &mut egui::Ui, salt: &str, key: u64, add: impl FnOnce(&mut egui::Ui) -> Out) -> Out {
    let id = egui::Id::new(("zikaron-tab-body", salt));
    let entry = shell_nav::entry_key(ui.ctx());
    if ui.ctx().data(|d| d.get_temp::<u64>(id.with("entry"))) != Some(entry) {
        ui.ctx().data_mut(|d| d.insert_temp(id.with("entry"), entry));
        motion::set_age(ui.ctx(), id, key, 3600.0);
    }
    motion::swap(ui, id, key, add)
}

pub(super) fn chord(ctx: &egui::Context, k: egui::Key) -> bool {
    ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, k))
}

fn grip_acts(ctx: &egui::Context, r: &egui::Response) {
    if r.drag_started() {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if r.double_clicked() {
        let maximized = ctx.input(|i| i.viewport().maximized).unwrap_or(false);
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    }
}

fn elide_in(ctx: &egui::Context, s: &str, font: egui::FontId, max_w: f32) -> String {
    let width = |w: &str| ctx.fonts_mut(|f| f.layout_no_wrap(w.to_string(), font.clone(), egui::Color32::BLACK).size().x);
    if width(s) <= max_w {
        return s.to_string();
    }
    let cs: Vec<char> = s.chars().collect();
    let cut = |keep: usize| cs[..keep].iter().collect::<String>() + "\u{2026}";
    let (mut lo, mut hi) = (0usize, cs.len().saturating_sub(1));
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if width(&cut(mid)) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    cut(lo)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    Family,
    Own(usize),
}

pub fn doing_now(family: Option<crate::task::Kind>, family_others: &[crate::task::Kind], own: &[Option<crate::task::Kind>]) -> Option<(Doing, usize)> {
    if family.is_none() {
        return (!own.is_empty()).then_some((Doing::Own(0), own.len()));
    }
    let mut seen: Vec<crate::task::Kind> = family.into_iter().chain(family_others.iter().copied()).collect();
    let mut n = seen.len();
    for k in own {
        match k {
            Some(k) if seen.contains(k) => {}
            Some(k) => {
                seen.push(*k);
                n += 1;
            }
            None => n += 1,
        }
    }
    Some((Doing::Family, n))
}
