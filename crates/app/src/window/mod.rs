use crate::action::{apply, Action, Applied};
use backup::{Bk, BkStep, RestoreFrom};
use crate::lang::{fill1, fill2, fill3, t, Key};
use crate::nav::{History, Place, Route, Section, Stack};
use crate::shell::{build_kind, Page, Shell};
use crate::task::Done;
use crate::shown::said;
use crate::shown::works::WorkLine;
use crate::turn;
use zikaron_ui::button::{self as key, Phase, Role};
use zikaron_ui::egui;
use zikaron_ui::icons::Glyph;
use zikaron_ui::kv::Val;
use zikaron_ui::mark::Mark;
use zikaron_ui::palette::{c, Tone as PillTone, C};
use zikaron_ui::toast::{Toasts, Tone};
use zikaron_ui::tokens::{self as tk, Type};
use zikaron_ui::{card, datepick, drop, fields, fold, full, input, mark, menu, motion, page, paint, pick, pin, rail, seg, sheet, skin, states, table, toggle, width};

pub const W: f32 = 1180.0;
pub const H: f32 = 760.0;
pub const MIN_W: f32 = zikaron_ui::tokens::RAIL_W + 2.0 * zikaron_ui::tokens::PAGE_PAD + zikaron_ui::tokens::MAIN_MIN_W;
pub const MIN_H: f32 = 560.0;

#[derive(Default)]
struct Typed {
    proxy: crate::proxycells::Cells,
    home: String,
    migrate: String,
    adopt: String,
    grant_dir: String,
    node_new: std::collections::BTreeMap<u64, String>,
    index_new: std::collections::BTreeMap<u64, String>,
    rest_new: std::collections::BTreeMap<u64, (String, crate::secret::Secret)>,
    chain_cells: Vec<String>,
    wiz_cells: Vec<String>,
    mirror_out: String,
    annotate_subject: String,
    annotate_note: String,
    work_note: String,
    work_note_took: String,
    batch_files: Vec<String>,
    for_fields: [String; 4],
    fetch_from: String,
    repo_path: String,
    pick_from: String,
    pick_ids: String,
    pick_to: String,
    kit_attach: String,
    kit_note: String,
    kit_out: String,
    kit_to: String,
    kit_to_key: String,
    badge_out: String,
    g_grantee: String,
    g_work: String,
    g_terms: String,
    gf_out: String,
    gf_original: bool,
    gf_listed: String,
    gf_sealed: bool,
    publish: String,
    publish_local: String,
    g_history: String,
    g_from: String,
    g_to: String,
    g_start_day: String,
    g_start_at: [String; 2],
    g_lasts: [String; 3],
    g_scope: String,
    g_upstream: String,
    g_exclusive: bool,
    rd_address: String,
    rd_dir: String,
    dg_address: String,
    dg_dir: String,
    dg_work: String,
    dg_from: String,
    dg_to: String,
    dg_snapshot: String,
    extract_to: String,
    vf_path: String,
    vf_work: String,
    vf_file: String,
    vt_typed: String,
    vt_note: String,
    vt_issuer_note: String,
    vt_grant: String,
    vt_dir: String,
    ck_typed: String,
    ck_ledgers: String,
    ck_endpoints: String,
    ck_registry: String,
    ck_from: String,
    ck_now: String,
    ck_file: String,
    ck_terms: String,
}

struct Win {
    shell: Shell,
    toasts: Toasts,
    typed: Typed,
    reaped: Option<crate::task::Reaped>,
    opened: Option<crate::ledgerx::Detail>,
    beat: turn::Beat,
    clash_modal: bool,
    clash_key: String,
    faults_told: usize,
    card_follows: bool,
    ux: Ux,
    asker: crate::platform::Asker,
    asks_which: bool,
    backdrop: Option<(zikaron_os::Window, bool, bool)>,
    asks_motion: bool,
    reads_behind: bool,
    reduced: bool,
    motion_asked: Option<f64>,
    painted_lang: crate::lang::Lang,
    drops: Option<crate::platform::drops::Watcher>,
    drop_window: crate::platform::drops::Window,
    drop_at: Option<egui::Pos2>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Out {
    Kit,
    Badge,
    Mirror,
    Snapshot,
}

const OLD_DATA_TAG: u64 = u64::MAX;

const CLI_SWITCHES_TAG: u64 = u64::MAX - 1;

const UPDATE_FETCH_TAG: u64 = u64::MAX - 2;

const UPDATE_OPEN_TAG: u64 = u64::MAX - 3;

pub const ROT_READ_EVERY: f64 = 15.0;

pub(super) fn wake_in(ctx: &egui::Context, secs: Option<f64>) {
    if let Some(s) = secs {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(s));
    }
}

impl Win {
    pub(super) fn seen(&self) -> crate::shown::Seen<'_> {
        crate::shown::seen(&self.shell)
    }

    fn draw(&mut self, ui: &mut egui::Ui) {
        self.turn(ui.ctx());
        self.paint(ui);
    }

    fn turn(&mut self, ctx: &egui::Context) {
        let _logic = zikaron_ui::motion::Logic::begin(ctx);
        let _road = crate::reads::Road::begin();
        let now = zikaron_ui::motion::now(ctx);
        self.faults_told = self.shell.bound_faults(self.faults_told);
        self.land(ctx, now);
        if turn::rows_asked(&self.shell) {
            self.ensure_rows(now);
        }
        for a in std::mem::take(&mut self.shell.door_told) {
            self.told(a, None, now);
        }
        if let Some((tx, cap)) = self.ux.u3.bump_press.clone() {
            if let Some(pressed) = turn::bump(&self.shell, &tx, cap) {
                self.ux.u3.bump_press = None;
                match pressed {
                    turn::Bump::Go => self.bump_go(tx, cap, now),
                    turn::Bump::Ask => {}
                    turn::Bump::Gone => self.ux.u3.confirm = None,
                }
            }
        }
        wake_in(ctx, turn::resume(&mut self.shell, self.ux.u3.bump_press.is_some(), now));
        turn::receipts(&self.shell);
        if ctx.input(|i| !i.events.is_empty() || i.pointer.delta() != egui::Vec2::ZERO) {
            self.ux.last_input = now;
        }
        self.beat.pen_look |= ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::WindowFocused(true) | egui::Event::PointerButton { pressed: true, .. })));
        if turn::pen(&mut self.shell, &mut self.beat) {
            self.ensure_rows(now);
        }
        if self.shell.idle_tick(self.ux.last_input, now) {
            self.ux.gate_clear();
            self.sheets_clear();
            self.ux.reroot = Default::default();
        }
        wake_in(ctx, turn::locks_in(&self.shell, self.ux.last_input, now));
        let quiet = self.ux.wizard.is_some();
        let mut rang: Vec<String> = Vec::new();
        if self.ux.wizard_asked {
            rang = said::alarms(&mut self.shell);
            rang.extend(said::notices(&mut self.shell));
        }
        if !quiet {
            self.say_line(said::rang(&rang), now);
        }
        if self.ux.wizard_asked && !quiet {
            if let Some(was) = crate::home::moved_unsaid() {
                self.say_line(Some(said::moved_from(&was)), now);
            }
        }
        if std::mem::take(&mut self.shell.attention) && !quiet {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Critical));
        }
        self.own_turn(ctx, now);
        wake_in(ctx, turn::tick(&mut self.shell, &mut self.beat, now));
        self.keep_draining(ctx);
    }

    fn keep_draining(&self, ctx: &egui::Context) {
        if let Some(every) = turn::draining(&self.shell) {
            ctx.request_repaint_after(every);
        }
    }

    fn paint(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let now = zikaron_ui::motion::now(&ctx);
        if self.asks_motion && self.motion_asked.map(|at| now < at || now - at > 2.0).unwrap_or(true) {
            self.motion_asked = Some(now);
            self.reduced = zikaron_os::reduce_motion();
        }
        zikaron_ui::motion::set_reduced(&ctx, self.reduced);
        zikaron_ui::drop::set_at(&ctx, self.drop_at);
        self.draw_frame(ui);
        if ctx.data_mut(|d| d.remove_temp::<String>(egui::Id::new("zikaron-copied"))).is_some() {
            self.toasts.say(t(Key::SaidCopied), Tone::Note, now);
        }
        let spoke = crate::lang::lang();
        if spoke != self.painted_lang {
            self.painted_lang = spoke;
            zikaron_ui::flow::retext(&ctx);
        }
        zikaron_ui::hand::finish(&ctx);
    }

    fn draw_frame(&mut self, ui: &mut egui::Ui) {
        let ctx = &ui.ctx().clone();
        zikaron_ui::probe::begin(ctx);
        let now = zikaron_ui::motion::now(&ctx);
        let blend = skin::follow(ctx, self.appearance());
        let follows = self.appearance() == skin::Appearance::System;
        if let Some((w, dark, followed)) = self.backdrop.as_mut() {
            if (blend > 0.5) != *dark || follows != *followed {
                (*dark, *followed) = (blend > 0.5, follows);
                zikaron_os::backdrop_appearance(*w, *dark, *followed);
            }
        }
        self.shortcuts(ctx, now);
        self.chrome(ui, now);
        self.paths_ask(ctx);
        self.tell_faults(now);
        self.toasts.set_labels(t(Key::ToastDetail), t(Key::ToastHideDetail), t(Key::ToastClose));
        let left = if self.rail_shown() { tk::RAIL_W } else { 0.0 };
        let drawn = self.toasts.draw(ctx, left);
        if let Some(tag) = drawn.pressed {
            self.toast_pressed(tag, now);
        }
        zikaron_ui::layer::fade_out(ctx);
        self.keep_draining(ctx);
    }

    fn toast_pressed(&mut self, tag: u64, now: f64) {
        if tag == OLD_DATA_TAG {
            if let Some(p) = self.shell.last_aside.clone() {
                self.act(Action::ViewOldData { root: p.display().to_string() }, now);
            }
        } else if tag == CLI_SWITCHES_TAG {
            self.go_cli_switches(now);
        } else if tag == UPDATE_FETCH_TAG {
            self.own_update_go(update::Press::Fetch, now, false);
        } else if tag == UPDATE_OPEN_TAG {
            self.own_update_go(update::Press::Open, now, false);
        } else {
            self.view_task(tag, now);
        }
    }

    fn appearance(&self) -> skin::Appearance {
        self.shell.machine.appearance.as_deref().and_then(skin::Appearance::named).unwrap_or_default()
    }
}

fn voice_tone(v: said::Voice) -> Tone {
    match v {
        said::Voice::Note => Tone::Note,
        said::Voice::Bad => Tone::Bad,
        said::Voice::Alert => Tone::Alert,
    }
}

pub(super) fn line_keys(l: &said::Line) -> Vec<(String, zikaron_ui::toast::Act)> {
    use zikaron_ui::toast::Act;
    let act = |p: &said::Press| match p {
        said::Press::Copy(x) => Act::Copy(x.clone()),
        said::Press::OldData => Act::Tag(OLD_DATA_TAG),
        said::Press::CliSwitches => Act::Tag(CLI_SWITCHES_TAG),
        said::Press::UpdateFetch => Act::Tag(UPDATE_FETCH_TAG),
        said::Press::UpdateOpen => Act::Tag(UPDATE_OPEN_TAG),
        said::Press::Task(k) => Act::Tag(*k as u64),
    };
    l.keys.iter().map(|(word, p)| (word.clone(), act(p))).collect()
}

impl eframe::App for Win {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(w) = self.drops.as_ref() {
            feed_drops(raw, w.hovering(), w.take());
        }
        let carrying = !raw.hovered_files.is_empty() || !raw.dropped_files.is_empty();
        let told = self.drops.as_ref().and_then(|w| w.at()).map(|(x, y)| crate::platform::drops::At::Points(x, y)).or_else(|| crate::platform::drops::pointer(self.drop_window));
        self.drop_at = if carrying { told.map(|at| drop_point(at, ctx.zoom_factor(), ctx.pixels_per_point())) } else { None };
        if !raw.hovered_files.is_empty() {
            ctx.request_repaint();
        }
    }

    fn logic(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        self.turn(ctx);
        if self.reads_behind {
            self.bar_turn(ctx, zikaron_ui::motion::now(ctx));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _f: &mut eframe::Frame) {
        self.paint(ui);
        if self.shell.rows_wanted.load(std::sync::atomic::Ordering::Relaxed) && self.rows_askable() {
            ui.ctx().request_repaint();
        }
        if self.reads_behind {
            self.about_window(ui.ctx());
        }
    }

    fn clear_color(&self, _v: &egui::Visuals) -> [f32; 4] {
        if zikaron_ui::material::glass() { [0.0; 4] } else { zikaron_ui::palette::canvas() }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.drops_let_go();
        if let Applied::Stopped(r) = apply(&mut self.shell, Action::Quit) {
            self.reaped = Some(r);
        }
        crate::keybox::lock();
    }
}

impl Win {
    pub(super) fn drops_let_go(&mut self) {
        if let Some(w) = self.drops.take() {
            w.stop();
        }
    }
}

pub(super) fn drop_point(at: crate::platform::drops::At, zoom: f32, pixels_per_point: f32) -> egui::Pos2 {
    match at {
        crate::platform::drops::At::Points(x, y) => egui::pos2(x as f32 / zoom, y as f32 / zoom),
        crate::platform::drops::At::Pixels(x, y) => egui::pos2(x as f32 / pixels_per_point, y as f32 / pixels_per_point),
    }
}

pub(super) fn feed_drops(raw: &mut egui::RawInput, hovering: bool, dropped: Vec<std::path::PathBuf>) {
    if hovering && raw.hovered_files.is_empty() {
        raw.hovered_files.push(egui::HoveredFile::default());
    }
    raw.dropped_files.extend(dropped.into_iter().map(|p| egui::DroppedFile { path: Some(p), ..Default::default() }));
}

impl Win {
    fn kind_word(&self, k: crate::task::Kind) -> Key {
        self.seen().kind_word(k)
    }

    pub(super) fn word_of(&self, k: crate::task::Kind) -> Key {
        self.ux.asked.iter().rev().find(|a| a.kind == k).map(|a| a.word).unwrap_or_else(|| self.kind_word(k))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Asked {
    pub(super) kind: crate::task::Kind,
    pub(super) word: Key,
    pub(super) rail: bool,
}

impl Win {
    fn paths_landed(&mut self, ctx: &egui::Context, landed: &[crate::task::Outcome]) {
        let pass = zikaron_ui::motion::pass(ctx);
        for o in landed.iter().filter(|o| o.kind == crate::task::Kind::Path) {
            let ticket = ctx.data_mut(|d| d.get_temp_mut_or_default::<PathMail>(path_mail()).ticket.take());
            match &o.result {
                Ok(Done::Path(Some(p))) => {
                    if let Some(site) = ticket {
                        ctx.data_mut(|d| d.get_temp_mut_or_default::<PathMail>(path_mail()).answer = Some((site, p.clone(), pass)));
                    }
                }
                Ok(_) | Err(_) => {}
            }
        }
        ctx.data_mut(|d| {
            let m = d.get_temp_mut_or_default::<PathMail>(path_mail());
            if m.answer.as_ref().is_some_and(|a| a.2 + 2 < pass) {
                m.answer = None;
            }
        });
    }

    fn paths_ask(&mut self, ctx: &egui::Context) {
        let Some((site, kind)) = ctx.data_mut(|d| d.get_temp_mut_or_default::<PathMail>(path_mail()).asked.take()) else {
            return;
        };
        if self.shell.tasks.in_flight(crate::task::Kind::Path) {
            let now = zikaron_ui::motion::now(&ctx);
            self.toasts.say(t(Key::PathAlreadyOpen), Tone::Note, now);
            return;
        }
        if kind == crate::platform::Pick::FileOrFolder && self.asks_which {
            self.ux.pick_which = Some(site);
            return;
        }
        match (self.asker)(kind) {
            Ok(wait) => {
                if crate::action::wait_path(&mut self.shell, wait) == crate::task::Spawned::Started {
                    ctx.data_mut(|d| d.get_temp_mut_or_default::<PathMail>(path_mail()).ticket = Some(site));
                }
            }
            Err(f) => self.shell.faults.push(f),
        }
    }
}

impl Win {
    fn act(&mut self, a: Action, now: f64) -> Applied {
        let word = action_word(&a);
        self.act_said(a, word, now)
    }

    pub(super) fn act_said(&mut self, a: Action, word: Option<Key>, now: f64) -> Applied {
        if matches!(a, Action::OpenEntry { .. }) {
            self.opened = None;
        }
        let want = match &a {
            Action::OpenEntry { id } => Some(id.clone()),
            _ => None,
        };
        if let Some(k) = task_of(&a) {
            self.ux.origin.retain(|(x, _, _)| *x != k);
            let h = self.hist().clone();
            self.ux.origin.push((k, self.ux.nav.stack, h));
        }
        self.tell_faults(now);
        self.ux.acting = word;
        let applied = apply(&mut self.shell, a);
        if applied == Applied::Started(crate::task::Kind::Gate) {
            self.ux.gate_site = None;
        }
        let r = self.told(applied, want, now);
        self.ux.acting = None;
        r
    }

    pub(super) fn note(&mut self, a: Action) -> Applied {
        let word = action_word(&a);
        let r = apply(&mut self.shell, a);
        if let Applied::Started(k) = r {
            let word = word.unwrap_or_else(|| self.kind_word(k));
            self.ux.asked.retain(|x| x.kind != k);
            self.ux.asked.push(Asked { kind: k, word, rail: false });
        }
        r
    }

    fn told_first(&mut self, applied: &Applied, want: Option<&str>) -> Option<String> {
        said::settle(&mut self.shell, applied);
        match applied {
            Applied::Started(k) => {
                let k = *k;
                let word = self.ux.acting.take().unwrap_or_else(|| self.kind_word(k));
                if matches!(k, crate::task::Kind::Vault | crate::task::Kind::Gate) {
                    self.ux.gated.retain(|(x, _)| *x != k);
                    self.ux.gated.push((k, word));
                }
                self.ux.asked.retain(|x| x.kind != k);
                self.ux.asked.push(Asked { kind: k, word, rail: true });
            }
            Applied::FreshDropped | Applied::IdentityMade { .. } => {
                self.ux.id_confirming = false;
                self.ux.id_confirm = Default::default();
                self.ux.id_words_open = false;
                self.ux.id_words_seen = false;
            }
            Applied::IdentityDeleted { .. } => return self.ux.id_deleting.take(),
            Applied::Genesised { .. } => self.ux.wiz_statement.clear(),
            Applied::Opened { .. } => self.read_detail(want),
            Applied::RecordedBatch { stopped: Some(_), .. } | Applied::HeldPartly { .. } => self.faults_told = self.shell.faults.len(),
            Applied::KitDropped { .. } => self.ux.u3.drop_armed = None,
            Applied::Granted { .. } => {
                self.ux.u4.relicense_signed = true;
                self.ux.u4.relicense_reveal = self.on_relicense_page();
                if std::mem::take(&mut self.ux.u4.grant_in_gate) {
                    self.grant_signed();
                }
            }
            Applied::Clashed(n) => self.clash_modal = *n > 0,
            Applied::Revoked { .. } => {
                let _ = self.ux.u3.revoking.take();
            }
            Applied::Trouble(f) if f.which() == Some(crate::fault::Known::Conflict) => self.clash_modal = true,
            _ => {}
        }
        None
    }

    pub(super) fn say_line(&mut self, line: Option<said::Line>, now: f64) {
        let Some(l) = line else { return };
        let (tone, keys) = (voice_tone(l.voice), line_keys(&l));
        self.toasts.say_keys(l.text, &l.next, &l.raw, tone, now, keys);
    }

    fn told(&mut self, applied: Applied, want: Option<String>, now: f64) -> Applied {
        let deleted = self.told_first(&applied, want.as_deref());
        let next = said::next_of(&applied);
        let out = match &applied {
            Applied::Mirrored { .. } => Some(Out::Mirror),
            Applied::Snapshot { .. } => Some(Out::Snapshot),
            _ => None,
        };
        let landing = out.and_then(|x| self.landing_note(x));
        let followed = self.followed_write(&applied);
        if let Applied::Trouble(f) = &applied {
            if crate::watchx::is_network(f) {
                self.say_fault(f, now);
            }
        } else {
            let word = match &applied {
                Applied::Refused(k) => Some(self.word_of(*k)),
                _ => None,
            };
            let quiet_wait = self.ux.reroot.open || followed.is_some();
            let line = said::applied(&applied, &said::Ctx { shell: &self.shell, word, label: &self.ux.id_new_label, deleted, landing, quiet_wait });
            self.say_line(line, now);
        }
        if next == Some(crate::action::Next::Send) && !matches!(applied, Applied::Upgraded { .. }) {
            let n = self.shell.sendable_here();
            if n > 0 {
                self.u3_open_confirm(U3Confirm::Send { count: n });
            } else if let Some(own) = self.shell.queue.items.iter().rev().find(|q| !q.step.in_flight()).map(|q| q.id.clone()) {
                self.ux.u3.follow = Some(own);
                self.ux.u3.card_step = None;
            }
        }
        if let Some(own) = followed {
            self.card_for(own);
        }
        if let Applied::Trouble(f) = &applied {
            if self.ux.id_modal.is_some() {
                self.ux.id_trouble = Some(f.clone());
            }
        }
        applied
    }

    pub(super) fn card_batch(&self) -> Option<usize> {
        let n = self.shell.sendable_here();
        (n > 0).then_some(n)
    }

    pub(super) fn goes_later(&self, own: &str, count: usize) -> bool {
        self.seen().goes_later(own, count)
    }

    pub(super) fn followed_write(&self, applied: &Applied) -> Option<String> {
        match applied {
            Applied::Queued { id, .. } if self.card_follows => Some(id.clone()),
            _ => None,
        }
    }

    pub(super) fn card_for(&mut self, own: String) {
        self.ux.u3.card_step = None;
        self.ux.u3.follow = Some(own);
        if let Some(n) = self.card_batch() {
            self.card_stepped(0);
            self.u3_open_confirm(U3Confirm::Send { count: n });
        }
    }

    fn card_stepped(&mut self, done: usize) {
        let left = self.ux.u3.follow.as_deref().and_then(|own| self.shell.batches_through(own)).unwrap_or(1);
        self.ux.u3.card_step = Some((done + 1, done + left));
    }

    pub(super) fn card_step(&self) -> Option<(usize, usize)> {
        self.ux.u3.follow.as_ref()?;
        self.ux.u3.card_step.filter(|(_, n)| *n > 1)
    }

    pub(super) fn card_follow_up(&mut self) {
        let Some(own) = self.ux.u3.follow.clone() else { return };
        if !self.shell.queue.items.iter().any(|q| q.id.eq_ignore_ascii_case(&own) && !q.step.in_flight()) {
            self.ux.u3.follow = None;
            self.ux.u3.card_step = None;
            return;
        }
        if self.any_sheet() || self.ux.u3.sending.is_some() || self.shell.tasks.in_flight(crate::task::Kind::Anchor) {
            return;
        }
        if let Some(n) = self.card_batch() {
            self.card_stepped(self.ux.u3.card_step.map_or(0, |(k, _)| k));
            self.u3_open_confirm(U3Confirm::Send { count: n });
        }
    }

    pub(super) fn act_carded(&mut self, a: Action, now: f64) -> Applied {
        self.card_follows = true;
        let r = self.act(a, now);
        self.card_follows = false;
        r
    }

    fn vault_or(&mut self, site: VaultSite, r: Applied, now: f64) {
        if r == Applied::Started(crate::task::Kind::Vault) {
            self.ux.vault_site = Some(site);
        } else if r == Applied::Started(crate::task::Kind::Gate) {
            self.ux.gate_site = Some(site);
        } else {
            self.vault_back(site, r, now);
        }
    }

    fn vault_back(&mut self, site: VaultSite, r: Applied, now: f64) {
        match site {
            VaultSite::Wizard => match r {
                Applied::Unlocked => self.ux.gate_clear(),
                Applied::Trouble(_) => {
                    self.ux.pin_shake = Some(now);
                    self.ux.pin.clear();
                    self.ux.pin_again.clear();
                }
                _ => {}
            },
            VaultSite::Change => match r {
                Applied::PinChanged => {
                    self.ux.gate_clear();
                    self.ux.id_close();
                }
                Applied::Trouble(f) => {
                    self.ux.pin_shake = Some(now);
                    self.ux.pin_again.clear();
                    self.ux.pin_old.clear();
                    self.ux.id_trouble = Some(f);
                }
                _ => {}
            },
            VaultSite::Gate => match r {
                Applied::Unlocked | Applied::Recovered | Applied::KeyboxReset | Applied::MachineAside { .. } => self.ux.gate_clear(),
                Applied::Trouble(f) => {
                    self.ux.pin_shake = Some(now);
                    self.ux.pin_again.clear();
                    let locked_out = self.shell.vault.is(crate::keybox::State::LockedOut);
                    if f.which() == Some(crate::fault::Known::KdfBelowFloor) {
                        self.ux.gate_reseal = true;
                        self.ux.pin_shake = None;
                    }
                    self.ux.gate_trouble = crate::shown::gate::trouble_said(&f, locked_out);
                }
                _ => {}
            },
            VaultSite::Words => match r {
                Applied::WordsShown => self.ux.pin_shake = None,
                Applied::Trouble(f) => {
                    self.ux.pin_shake = Some(now);
                    self.ux.id_trouble = Some(f);
                }
                _ => {}
            },
            VaultSite::Backup => self.bk_back(r, now),
            VaultSite::Persona => self.persona_back(r, now),
            VaultSite::Reroot => {
                if let Applied::Trouble(f) = r {
                    self.ux.reroot.landed = Some(f);
                }
            }
            VaultSite::CliPass => match r {
                Applied::CliPassAdded { pass, .. } => {
                    self.ux.pass_pin.clear();
                    self.ux.pass_out = Some(pass);
                }
                Applied::Trouble(f) => {
                    self.ux.pin_shake = Some(now);
                    self.ux.pass_pin.clear();
                    self.ux.pass_trouble = Some(f);
                }
                _ => {}
            },
            VaultSite::Cli => match r {
                Applied::CliAloneSet(_) => self.cli_close(),
                Applied::Trouble(f) => {
                    self.ux.pin_shake = Some(now);
                    self.ux.cli_trouble = Some(f);
                }
                _ => {}
            },
            VaultSite::Id => match r {
                Applied::Trouble(f) => {
                    self.ux.pin_shake = Some(now);
                    self.ux.id_trouble = Some(f);
                }
                r if !id_sheet_stays(&r) => self.ux.id_close(),
                _ => {}
            },
        }
    }
}

fn id_sheet_stays(r: &Applied) -> bool {
    use crate::task::Kind;
    match r {
        Applied::Trouble(_) | Applied::Refused(_) | Applied::FreshWords => true,
        Applied::Started(k) => !matches!(k, Kind::Seat | Kind::Keystore),
        _ => false,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PinSaid {
    Gate,
    Sheet,
    Toast,
}

impl Win {
    fn take_first_pin(&mut self, now: f64, said_at: PinSaid) -> bool {
        let pin = std::mem::take(&mut self.ux.pin);
        match crate::keybox::pin_trouble(pin.expose()) {
            None => {
                self.ux.pin_again = pin;
                true
            }
            Some(why) => {
                self.ux.pin_shake = Some(now);
                let f = crate::fault::Fault::known(crate::fault::Known::PinShape, why.as_str().to_string());
                let said = crate::shown::gate::pin_said(why);
                match said_at {
                    PinSaid::Gate => self.ux.gate_trouble = Some(said.to_string()),
                    PinSaid::Sheet => self.ux.pin_why = Some(said),
                    PinSaid::Toast => self.toasts.say_full(said.to_string(), "", &f.shown(), Tone::Bad, now),
                }
                false
            }
        }
    }

    fn say_fault(&mut self, f: &crate::fault::Fault, now: f64) {
        if self.bridge_shows(f) {
            return;
        }
        let line = said::fault(&self.shell, f, self.ux.u4.import_open);
        self.say_line(Some(line), now);
    }

    fn tell_faults(&mut self, now: f64) {
        let n = self.shell.faults.len();
        if self.faults_told > n {
            self.faults_told = n;
        }
        let shut = self.shell.vault.gate_up();
        for i in self.faults_told..n {
            let f = self.shell.faults[i].clone();
            if said::quiet(&f, shut) || self.sheet_shows(&f) {
                continue;
            }
            self.say_fault(&f, now);
        }
        self.faults_told = n;
    }

    fn sheet_shows(&self, f: &crate::fault::Fault) -> bool {
        let ux = &self.ux;
        let backup = self.shell.failed.get(&crate::task::Kind::Backup);
        [
            ux.id_modal.is_some().then_some(ux.id_trouble.as_ref()).flatten(),
            ux.bk.is_some().then_some(ux.bk_trouble.as_ref()).flatten(),
            ux.bk.is_some().then_some(backup).flatten(),
            (ux.persona.sheet.is_some() || ux.persona.consent).then_some(ux.persona.trouble.as_ref()).flatten(),
            ux.reroot.open.then_some(ux.reroot.trouble.as_ref()).flatten(),
            ux.cli_sheet.then_some(ux.cli_trouble.as_ref()).flatten(),
            ux.pass_open.then_some(ux.pass_trouble.as_ref()).flatten(),
            matches!(ux.u3.form, Some(U3Form::Annotate)).then_some(ux.annotate_why.as_ref().map(|(_, x)| x)).flatten(),
            ux.chain_sheet.then_some(ux.chain_trouble.as_ref()).flatten(),
            ux.chain_move.is_some().then_some(ux.move_trouble.as_ref()).flatten(),
            ux.wiz_own_page.then_some(ux.wiz_trouble.as_ref()).flatten(),
        ]
        .into_iter()
        .flatten()
        .any(|x| x == f)
            || (ux.u4.import_open && ux.u4.import_err.as_ref().is_some_and(|(_, _, raw)| *raw == f.shown()))
            || ((ux.chain_sheet || ux.wiz_own_page) && f.which() == Some(crate::fault::Known::ContractCheck))
            || self.bridge_shows(f)
    }
}

fn task_of(a: &Action) -> Option<crate::task::Kind> {
    use crate::task::Kind;
    Some(match a {
        Action::CheckPayload { .. } => Kind::Check,
        Action::AuditCheck | Action::AuditOthers => Kind::Behind,
        Action::VerifyWork { .. } => Kind::Verify,
        Action::SeeFile { .. } => Kind::Fingerprint,
        Action::ExtractOriginals { .. } => Kind::Extract,
        Action::ReadBook { .. } => Kind::Book,
        Action::Diligence { .. } => Kind::Diligence,
        Action::ExportKit { .. } => Kind::Kit,
        Action::ExportBadge { .. } => Kind::Badge,
        Action::ExportGrantFile { .. } | Action::ExportMirror { .. } => Kind::Gate,
        Action::ReviewVault => Kind::Review,
        Action::Reconcile => Kind::Reconcile,
        Action::Measure => Kind::Archive,
        Action::ReadChain => Kind::Chain,
        Action::ReadChainTime => Kind::ChainTime,
        Action::AddChain { .. } | Action::ChooseChain { .. } => Kind::ChainCheck,
        Action::SelfCheck => Kind::SelfCheck,
        Action::CheckPublished { .. } => Kind::Publish,
        Action::SendBatch { .. } | Action::BumpFee { .. } => Kind::Anchor,
        Action::FetchLedger { .. } => Kind::Fetch,
        Action::FetchAside { .. } => Kind::Fetch,
        _ => return None,
    })
}

pub enum Start {
    Page(Page),
    Place(Place, bool),
    Scene(Scene),
}

pub struct FaceReading {
    pub width: f32,
    pub right_widget: f32,
    pub right_text: f32,
    pub rows: usize,
    pub tables: Vec<zikaron_ui::probe::Took>,
    pub inner: Option<bool>,
    pub inner_right: Option<f32>,
    pub inner_head: Option<String>,
    pub inner_head_keys: Option<bool>,
    pub inner_history: Option<(bool, bool)>,
    pub route: String,
    pub inner_route: Option<String>,
    pub texts: Vec<String>,
    pub cells: Vec<CellFit>,
    pub justified_texts: usize,
    pub tiles: Vec<(egui::Rect, bool)>,
}

pub struct CellFit {
    pub width: f32,
    pub over: usize,
    pub wrapped: usize,
}

#[derive(Clone, Debug)]
struct ExtractFrom {
    path: String,
    takes: Option<Result<zikaron_glue::extract::Plan, zikaron_glue::extract::Refused>>,
    names: Vec<(String, String)>,
}

#[derive(Default)]
struct Ux {
    bridge_sheet: Option<crate::bridge::Sheet>,
    bridge_trying: Option<(crate::bridge::Amount, u64)>,
    bridge_dropped: Option<u64>,
    bridge_sending: Option<u64>,
    bridge_trouble: Option<crate::fault::Fault>,
    bridge_acting: bool,
    update_notice: Option<(u64, crate::update::Say)>,
    about_open: bool,
    about_icon: Option<egui::TextureHandle>,
    register_at: Option<String>,
    watch_rows: Option<Vec<crate::watchx::Row>>,
    wiz_from: Option<(crate::roles::Role, Stack, Option<Place>, Option<History>)>,
    wiz_exit_ask: bool,
    bk: Option<Bk>,
    bk_step: BkStep,
    bk_path: String,
    bk_pw: crate::secret::Secret,
    bk_pw2: crate::secret::Secret,
    bk_pin: crate::secret::Secret,
    bk_dir: String,
    bk_trouble: Option<crate::fault::Fault>,
    cli_sheet: bool,
    cli_pin: crate::secret::Secret,
    cli_span: [String; 3],
    cli_never: bool,
    cli_trouble: Option<crate::fault::Fault>,
    pass_open: bool,
    pass_note: String,
    pass_pin: crate::secret::Secret,
    pass_out: Option<crate::secret::Secret>,
    pass_for_ai: bool,
    pass_drop: Option<String>,
    pass_trouble: Option<crate::fault::Fault>,
    fetch_pw: crate::secret::Secret,
    fetch_held: crate::secret::Secret,
    landings: Vec<(Out, crate::home::Chosen)>,
    search: std::collections::BTreeMap<&'static str, String>,
    range: std::collections::BTreeMap<&'static str, (String, String)>,
    nav: skeleton::Frame,
    wizard: Option<crate::nav::Step>,
    wizard_asked: bool,
    vault_absent: Option<bool>,
    wizard_forced: bool,
    confirm_genesis: bool,
    confirm_adopt: bool,
    wiz_adopt: String,
    upgrade_open: bool,
    upgrade_put_away: bool,
    upgrade_came_up: bool,
    upgrade_cost_for: Option<crate::upgradex::Stage>,
    rotate_open: bool,
    rotate_put_away: bool,
    rot_read_at: f64,
    rot_words: u8,
    rot_words_open: bool,
    rot_pending: bool,
    rot_unhomed: bool,
    rot_words_note: Option<crate::action::WordsNote>,
    rot_bookless: bool,
    rot_unchecked: Option<String>,
    rot_words_unchecked: Option<crate::roles::Role>,
    rot_confirm: [crate::secret::Secret; 3],
    rot_walked: bool,
    rot_to_given: bool,
    rot_new_words: bool,
    rot_addr: String,
    rot_asked: String,
    rot_sweep_addr: Option<String>,
    rot_sweep_asked: String,
    rot_sweep_said: Option<String>,
    lang_for: Option<Option<std::path::PathBuf>>,
    page_seen: Option<Page>,
    page_drops: bool,
    now: f64,
    dir_sheet: Option<settings::DirSheet>,
    dir_waiting: bool,
    cap_edit: fields::SavedEdit,
    asks_edit: fields::SavedEdit,
    node_err: std::collections::BTreeMap<u64, crate::lang::Words>,
    index_err: std::collections::BTreeMap<u64, crate::lang::Words>,
    rest_err: std::collections::BTreeMap<u64, (bool, crate::lang::Words)>,
    chain_sheet: bool,
    chain_tab: usize,
    chain_asked: bool,
    chain_trouble: Option<crate::fault::Fault>,
    chain_empty: Vec<usize>,
    chain_seek: bool,
    chain_index_edited: bool,
    chain_index_cleared: bool,
    chain_move: Option<(u64, Option<usize>)>,
    move_trouble: Option<crate::fault::Fault>,
    wiz_own_page: bool,
    wiz_tab: usize,
    wiz_asked: bool,
    wiz_trouble: Option<crate::fault::Fault>,
    wiz_empty: Vec<usize>,
    wiz_index_edited: bool,
    wiz_index_cleared: bool,
    publish_sheet: bool,
    publish_edit: bool,
    proxy_manual: bool,
    proxy_seeded: bool,
    asked: Vec<Asked>,
    acting: Option<Key>,
    gated: Vec<(crate::task::Kind, Key)>,
    landed: std::collections::BTreeMap<crate::task::Kind, (bool, f64)>,
    origin: Vec<(crate::task::Kind, Stack, History)>,
    wiz_statement: String,
    wiz_network: Option<String>,
    wiz_gas_asked: Option<u64>,
    wiz_gas_seen: Option<f64>,
    wiz_gas_not_seen: bool,
    audit_edit: fields::SavedEdit,
    review_edit: fields::SavedEdit,
    edits_owner: Option<(Option<std::path::PathBuf>, Option<String>, Option<crate::roles::Role>)>,
    other_held: crate::reads::Cell<(u64, bool), std::sync::Arc<Option<crate::shown::verify::OtherView>>>,
    other_face: crate::reads::Cell<(u64, bool, String), std::sync::Arc<Option<(crate::ledgerx::Row, &'static str, String, bool)>>>,
    u3: U3,
    u4: U4,
    persona: persona::PersonaUx,
    reroot: reroot::RerootUx,
    other_hop: (String, usize),
    id_modal: Option<IdModal>,
    id_tab: usize,
    id_words: [crate::secret::Secret; 12],
    id_seat: Option<crate::roles::Role>,
    id_label: String,
    id_new_label: String,
    id_network: Option<String>,
    id_switch_open: Option<String>,
    id_deleting: Option<String>,
    id_delete_ledgers: Vec<crate::roles::Role>,
    id_delete_backup: Option<crate::identity::BackupSeen>,
    migrate_landing: Option<crate::home::Chosen>,
    id_hex: crate::secret::Secret,
    id_ks_path: String,
    id_ks_pw: crate::secret::Secret,
    id_confirm: [crate::secret::Secret; 3],
    id_confirming: bool,
    id_words_open: bool,
    id_words_seen: bool,
    id_pw: crate::secret::Secret,
    id_pw2: crate::secret::Secret,
    id_dir: String,
    id_trouble: Option<crate::fault::Fault>,
    id_auth_waiting: bool,
    id_pin: crate::secret::Secret,
    pin: crate::secret::Secret,
    pin_again: crate::secret::Secret,
    pin_old: crate::secret::Secret,
    gate_recover: bool,
    gate_trouble: Option<String>,
    pin_words: [crate::secret::Secret; 12],
    gate_words_ready: bool,
    gate_file_ready: bool,
    pin_ks_path: String,
    pin_ks_pw: crate::secret::Secret,
    pin_shake: Option<f64>,
    pin_why: Option<&'static str>,
    annotate_why: Option<(bool, crate::fault::Fault)>,
    vault_site: Option<VaultSite>,
    gate_site: Option<VaultSite>,
    gate_reseal: bool,
    gate_aside: Option<crate::home::AsidePlan>,
    gate_aside_trouble: Option<crate::fault::Fault>,
    last_input: f64,
    cli_path_seen: f64,
    sheet_shake: Option<f64>,
    sizes: std::collections::BTreeMap<String, Option<u64>>,
    files_of: std::collections::BTreeMap<String, (u64, Vec<String>)>,
    snapshot_sheet: bool,
    extract_sheet: bool,
    extract_from: Option<ExtractFrom>,
    out_sheet: Option<grants::OutSheet>,
    out_waiting: bool,
    clean_sheet: bool,
    pick_which: Option<egui::Id>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum VaultSite {
    Wizard,
    Change,
    Gate,
    Words,
    Id,
    Backup,
    Cli,
    Persona,
    Reroot,
    CliPass,
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum IdModal {
    New,
    Import,
    Words,
    Switch,
    Delete(String),
    Backup,
    Name(String),
    Pin,
    Primary(String),
}

impl Ux {
    fn id_open(&mut self, m: IdModal) {
        self.id_form_clear();
        self.pin_why = None;
        self.id_modal = Some(m);
    }

    fn gate_clear(&mut self) {
        self.pin.clear();
        self.pin_again.clear();
        self.pin_old.clear();
        for w in self.pin_words.iter_mut() {
            w.clear();
        }
        self.pin_ks_path.clear();
        self.pin_ks_pw.clear();
        self.pin_shake = None;
        self.gate_recover = false;
        self.gate_reseal = false;
        self.gate_trouble = None;
        self.gate_words_ready = false;
        self.gate_file_ready = false;
        self.gate_aside = None;
        self.gate_aside_trouble = None;
    }

    fn row_turn(&self, now: f64) -> bool {
        (!self.pin_again.is_empty() && self.pin.is_empty()) || self.pin_shake.is_some_and(|at| now - at < 0.5)
    }

    fn gate_back(&mut self) {
        for w in self.pin_words.iter_mut() {
            w.clear();
        }
        self.pin_ks_path.clear();
        self.pin_ks_pw.clear();
        self.pin.clear();
        self.pin_again.clear();
        self.gate_recover = false;
        self.gate_trouble = None;
        self.gate_words_ready = false;
        self.gate_file_ready = false;
    }

    fn id_close(&mut self) {
        self.id_modal = None;
        self.id_form_clear();
    }

    fn id_form_clear(&mut self) {
        self.id_trouble = None;
        self.id_auth_waiting = false;
        self.id_confirming = false;
        self.id_confirm = Default::default();
        self.id_words_open = false;
        self.id_words_seen = false;
        for w in self.id_words.iter_mut() {
            w.clear();
        }
        self.id_label.clear();
        self.id_new_label.clear();
        self.id_network = None;
        self.id_hex.clear();
        self.id_ks_pw.clear();
        self.id_pw.clear();
        self.id_pw2.clear();
        self.id_pin.clear();
        self.pin.clear();
        self.pin_again.clear();
        self.pin_old.clear();
        self.pin_shake = None;
    }

    fn claim(&mut self, k: crate::task::Kind) -> Option<Asked> {
        let had = self.asked.iter().rev().find(|x| x.kind == k && x.rail).copied();
        self.asked.retain(|x| x.kind != k);
        had
    }
}

#[derive(Clone, Debug, PartialEq)]
enum U3Confirm {
    Retract { subject: String },
    Send { count: usize },
    Bump { tx: String },
    NoEstimate { count: usize, why: String, next: String, raw: String },
    NotSent { count: usize, why: String, next: String, raw: String },
    Grant,
    Revoke { grant: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum U3Form {
    Annotate,
}

#[derive(Default)]
struct U3 {
    confirm: Option<U3Confirm>,
    form: Option<U3Form>,
    send_after_estimate: Option<usize>,
    follow_audit: Option<u8>,
    estimate_from: f64,
    estimating: Option<usize>,
    bump_press: Option<(String, u64)>,
    recording: Option<Vec<String>>,
    sending: Option<u64>,
    follow: Option<String>,
    card_step: Option<(usize, usize)>,
    led_filter: usize,
    audit_open: bool,
    grant_days: u32,
    grant_days_set: bool,
    chain_time_asked: bool,
    new_anchor: Option<u8>,
    others_tab: usize,
    opened_tried: Option<String>,
    check_refused: Option<crate::fault::Fault>,
    check_for: Option<String>,
    others_for: Option<String>,
    ck_source_open: Option<usize>,
    drop_armed: Option<String>,
    link_typed: Vec<(String, String, bool)>,
    revoke_case: String,
    revoking: Option<String>,
    kit_preview: Option<(String, Result<(Vec<String>, Vec<String>), String>)>,
    kit_made_for: Option<String>,
    kit_drawn_at: Option<u64>,
    kit_names: Option<(String, Vec<(String, Result<Option<(String, bool)>, String>)>)>,
    kit_orig: Option<(String, Result<Vec<crate::kitx::Listed>, String>)>,
    kit_withdrawn: Vec<String>,
    kit_orig_off: std::collections::BTreeSet<String>,
    kit_folder: bool,
    kit_addressed: bool,
    kit_companion: Option<bool>,
    keys_details: bool,
    kit_admit: Option<(String, Option<crate::kitx::Originals>)>,
    kit_pick: Option<KitPick>,
    work_pick: bool,
    terms: Option<TermsFile>,
}

struct KitPick {
    ids: Vec<String>,
}

struct TermsFile {
    path: String,
    name: String,
    size: Option<u64>,
    hex: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OneStop {
    File,
    Terms,
}

impl OneStop {
    fn title(self) -> Key {
        match self {
            OneStop::File => Key::U3File,
            OneStop::Terms => Key::OsTerms,
        }
    }

    fn salt(self) -> &'static str {
        match self {
            OneStop::File => "check-file",
            OneStop::Terms => "check-terms",
        }
    }
}

#[derive(Default)]
struct U4 {
    vault_by_issuer: bool,
    verify_again: bool,
    see_asked: bool,
    import_open: bool,
    import_err: Option<(String, String, String)>,
    grant_file_seen: Option<(String, Option<Result<String, crate::fault::Fault>>)>,
    confirm: Option<U4Confirm>,
    relicense_signed: bool,
    relicense_reveal: bool,
    grant_in_gate: bool,
    verify_autorun: bool,
    verify_asked: Option<String>,
    verify_refused: Option<crate::fault::Fault>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum U4Confirm {
    Relicense { grant: String },
}

use own::{own_delete_effect, own_net_key, own_stage, own_start, OwnBk};
pub use crate::shown::said::held_said;
use crate::shown::said::{action_word, backup_content, cli_expiry_said, done_is_bad, task_key, task_long};

mod about;
mod backup;
mod bridge;
mod chainmove;
mod chainpages;
mod check;
mod chrome;
mod common;
mod drive;
mod ethbridge;
mod faces;
mod gate;
mod grants;
mod home;
mod landing;
mod identity;
mod kit;
mod ledger;
mod mirror;
mod modals;
mod network;
mod pages;
mod probes;
mod others;
mod persona;
mod reroot;
mod own;
mod settings;
mod skeleton;
mod shared;
mod vault;
mod verify;
mod watch;
mod wizard;
mod wizard_own;
mod update;
mod works;
pub use self::faces::*;
pub use self::drive::*;
pub use self::probes::*;
pub use self::chrome::{doing_now, Doing};
pub use self::persona::{model as persona_model, other_block, probe_persona_run, Block as PersonaBlock, Does as PersonaDoes, Line as PersonaLine, Model as PersonaModel, PersonaOut, PersonaStep, Press as PersonaPress, Sheet as PersonaSheet, Value as PersonaValue};
use self::pages::*;
use self::chrome::{stagger, tab_body};
use self::common::*;

#[cfg(test)]
mod tests {
    #[test]
    fn each_opening_of_the_identity_card_starts_from_an_empty_form() {
        let mut ux = super::Ux::default();
        ux.id_new_label = "named in the first run".into();
        ux.id_open(super::IdModal::New);
        assert_eq!(ux.id_new_label, "", "a name the first run left is not carried into the card");
        ux.id_new_label = "half typed".into();
        ux.id_close();
        ux.id_open(super::IdModal::New);
        assert_eq!(ux.id_new_label, "", "a card closed half filled opens empty");
        ux.id_new_label = "half typed".into();
        ux.id_open(super::IdModal::Import);
        assert_eq!((ux.id_new_label.as_str(), ux.id_modal.clone()), ("", Some(super::IdModal::Import)), "one card opened over another starts empty");
    }

    #[test]
    fn a_mismatch_is_said_by_its_kind_never_its_token() {
        use crate::verifyx::{Mismatch, Rejected};
        let refused = Rejected::plain("/p/x.entry", "UNREADABLE");
        let cases = [
            (Mismatch::Kit { verdict: "E_KIT_FILE", subject: "/k/files/a.txt" }, "a.txt"),
            (Mismatch::Invalid { path: "entries/y", token: "BAD_SIG" }, "entries/y"),
            (Mismatch::Rejected(&refused), "x.entry"),
            (Mismatch::Unanchored("0x02"), "0x02"),
            (Mismatch::WorkAbsent, ""),
        ];
        for (m, value) in &cases {
            let said = crate::lang::both_of(|| crate::shown::words::mismatch_said(m));
            for words in [&said.zh, &said.en] {
                assert!(!words.is_empty() && words.contains(value), "{m:?}: {words}");
                for token in ["E_KIT_FILE", "BAD_SIG", "UNREADABLE", "unanchored", "work absent"] {
                    assert!(!words.contains(token), "{m:?} says {token}: {words}");
                }
            }
        }
    }

    #[test]
    fn the_grant_file_toast_names_the_folder_it_stands_in() {
        use crate::lang::{both_of, fill2, Key};
        let file = "/srv/exports/grant-ab.zkgrant";
        assert_eq!(super::said::folder_of(file), "exports");
        let said = both_of(|| super::said::grant_file_said(file));
        let want = both_of(|| fill2(Key::SaidGrantFile, "grant-ab.zkgrant", "exports"));
        assert_eq!((said.zh, said.en), (want.zh, want.en));
    }

    fn row(kind: zikaron_glue::book::Kind, raw: &str) -> crate::ledgerx::Row {
        crate::ledgerx::Row {
            law: zikaron_glue::book::Law::Two,
            seq: 3,
            kind,
            id: format!("0x{}", "ab".repeat(32)),
            prev: None,
            author: format!("0x{}", "cd".repeat(20)),
            summary: String::new(),
            lamp: crate::ledgerx::Lamp::Landed,
            tx: None,
            bytes: 0,
            work: None,
            facts: crate::ledgerx::Facts { raw_type: raw.to_string(), ..Default::default() },
            anchored_at: None,
        }
    }

    #[test]
    fn the_type_row_says_the_kind_in_words() {
        use zikaron_glue::book::Kind as K;
        assert_eq!(crate::shown::words::type_words(&row(K::History, "history")), (super::Key::TagAnchor, None));
        assert_eq!(crate::shown::words::type_words(&row(K::Grant, "grant")), (super::Key::KindGrant, None));
        assert_eq!(crate::shown::words::type_words(&row(K::Revocation, "revocation")), (super::Key::KindRevocation, None));
        assert_eq!(crate::shown::words::type_words(&row(K::Retraction, crate::retractx::ENTRY_TYPE)), (super::Key::V2KindRetraction, None));
        assert_eq!(crate::shown::words::type_words(&row(K::Other, "someone-elses-type")), (super::Key::KindOther, Some("someone-elses-type".to_string())));
        for k in [K::Genesis, K::History, K::Grant, K::Revocation, K::Adoption, K::Succession, K::Migration, K::Annotation] {
            let (key, raw) = crate::shown::words::type_words(&row(k, k.as_str()));
            assert!(raw.is_none(), "{k:?}: no type as written for a known kind");
            assert_ne!(crate::lang::t(key), k.as_str(), "{k:?}: said in words, not by its program name");
        }
    }

    #[test]
    fn every_task_kind_has_its_own_name() {
        let mut seen: Vec<super::Key> = Vec::new();
        for k in crate::task::Kind::ALL {
            let key = super::task_key(k);
            assert!(!seen.contains(&key), "{} borrows another kind's name", k.as_str());
            seen.push(key);
        }
    }
}

#[cfg(test)]
mod drop_points {
    use super::egui;
    use crate::platform::drops::At;

    #[test]
    fn a_place_the_system_gives_is_turned_into_the_frames_points() {
        assert_eq!(super::drop_point(At::Points(300.0, 120.0), 1.0, 2.0), egui::pos2(300.0, 120.0), "points as the window's own: as given");
        assert_eq!(super::drop_point(At::Points(300.0, 120.0), 1.5, 2.0), egui::pos2(200.0, 80.0), "points under a zoom: divided by it");
        assert_eq!(super::drop_point(At::Pixels(600.0, 240.0), 1.0, 2.0), egui::pos2(300.0, 120.0), "pixels: divided by the pixels a point takes");
    }
}
