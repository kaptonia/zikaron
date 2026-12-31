use super::*;

pub use crate::shown::words::{lamp_label, row_face_words};
pub(super) use crate::shown::words::{appearance_label, badge_key, badge_tone, cli_anchor_label, first_anchor_say, head_tail, human_summary, id_kind_key, id_seat_key, id_seat_row_key, lamp_mark, lamp_pill, row_face, row_kind_key, size_say, zone_label};

impl Win {
    pub(super) fn ck_side(&mut self, which: OneStop) -> &mut String {
        match which {
            OneStop::File => &mut self.typed.ck_file,
            OneStop::Terms => &mut self.typed.ck_terms,
        }
    }

    pub(super) fn check_action(&self) -> Action {
        Action::CheckPayload {
            typed: self.typed.ck_typed.clone(),
            ledgers: self.typed.ck_ledgers.clone(),
            endpoints: self.typed.ck_endpoints.clone(),
            registry: self.typed.ck_registry.clone(),
            from_block: self.typed.ck_from.clone(),
            now: self.typed.ck_now.clone(),
            file: self.typed.ck_file.clone(),
            terms: self.typed.ck_terms.clone(),
        }
    }

    pub(super) fn remember_landing(&mut self, out: Out, c: &crate::home::Chosen) {
        self.ux.landings.retain(|(o, _)| *o != out);
        self.ux.landings.push((out, c.clone()));
    }

    pub(super) fn landing_note(&mut self, out: Out) -> Option<String> {
        let at = self.ux.landings.iter().position(|(o, _)| *o == out)?;
        let (_, c) = self.ux.landings.remove(at);
        c.why.say().map(|k| fill1(k, &width::file_name(&c.at.display().to_string())))
    }

    pub(super) fn landing_ok(given: &str) -> bool {
        crate::home::landing(given).is_ok()
    }

    pub(super) fn wiz_network_pick(&self) -> String {
        let raw = self.ux.wiz_network.clone().or_else(|| self.wiz_network_chosen()).unwrap_or_else(|| crate::machine::pick(&self.shell.machine));
        crate::own::NetPick::of_name(&raw).name().to_string()
    }

    pub(super) fn wiz_network_chosen(&self) -> Option<String> {
        self.seen().network_chosen()
    }
}

pub(super) fn joined(words: &[crate::secret::Secret]) -> crate::secret::Secret {
    let mut out = crate::secret::Secret::new();
    for (i, w) in words.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(w.expose().trim());
    }
    out
}

pub const ARGS_LINE: &str = "E_ARGS the window takes no arguments";

pub fn refuse_arguments() -> i32 {
    speak_this_machines_language();
    without_window(ARGS_LINE, t(Key::SaidNoWindowArgs).to_string());
    2
}

pub fn data_line(given: &str) -> String {
    format!("E_ARGS {} is not a full path: {given}", zikaron_os::DATA_VAR)
}

pub fn refuse_data() -> Option<i32> {
    let Err(zikaron_os::NoData::NotAbsolute(p)) = crate::platform::data_dir() else { return None };
    speak_this_machines_language();
    let given = p.display().to_string();
    without_window(&data_line(&given), fill2(Key::SaidNoWindowData, zikaron_os::DATA_VAR, &given));
    Some(2)
}

pub(super) fn without_window(line: &str, sentence: String) {
    crate::platform::say_without_window(line, &sentence);
}

pub(super) fn speak_this_machines_language() {
    if let Some(l) = crate::machine::read_face().ok().and_then(|m| m.lang) {
        crate::lang::set(l);
    }
}

pub(super) fn fresh_win(shell: Shell, typed: Typed, ux: Ux) -> Win {
    Win {
        shell,
        toasts: Toasts::new(),
        typed,
        reaped: None,
        opened: None,
        beat: Default::default(),
        clash_modal: false,
        clash_key: String::new(),
        faults_told: 0,
        card_follows: false,
        ux,
        asker: crate::platform::ask_path,
        asks_which: crate::platform::asks_file_or_folder(),
        backdrop: None,
        asks_motion: false,
        reads_behind: false,
        reduced: false,
        motion_asked: None,
        painted_lang: crate::lang::lang(),
        drops: None,
        drop_window: crate::platform::drops::Window::Other,
        drop_at: None,
    }
}

pub struct SendProbe {
    win: Win,
    t: f64,
    held: Option<SendHeld>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendHeld {
    NotDrawn,
    Reading,
    Out,
    Nothing,
    Greyed,
}

impl SendProbe {
    pub fn pressed(shell: Shell, count: usize) -> SendProbe {
        let mut ux = Ux::default();
        ux.wizard_asked = true;
        ux.u3.confirm = Some(U3Confirm::Send { count });
        ux.u3.sending = Some(shell.tasks.landings(crate::task::Kind::Anchor));
        let mut win = fresh_win(shell, Typed::default(), ux);
        win.faults_told = usize::MAX;
        SendProbe { win, t: 0.0, held: None }
    }

    pub fn frame(&mut self, ctx: &egui::Context) -> bool {
        self.t += 0.1;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 760.0));
        let input = egui::RawInput { screen_rect: Some(screen), time: Some(self.t), ..Default::default() };
        let win = &mut self.win;
        let _ = ctx.run_ui(input, |ui| win.draw(ui));
        self.win.ux.u3.confirm.is_some()
    }

    pub fn shell(&mut self) -> &mut Shell {
        &mut self.win.shell
    }

    pub fn open(shell: Shell, count: usize) -> SendProbe {
        let mut ux = Ux::default();
        ux.wizard_asked = true;
        ux.u3.confirm = Some(U3Confirm::Send { count });
        let mut win = fresh_win(shell, Typed::default(), ux);
        win.faults_told = usize::MAX;
        SendProbe { win, t: 0.0, held: None }
    }

    pub fn home(shell: Shell) -> SendProbe {
        let mut ux = Ux::default();
        ux.wizard_asked = true;
        let mut win = fresh_win(shell, Typed::default(), ux);
        win.faults_told = usize::MAX;
        win.send_all_unanchored(0.0);
        SendProbe { win, t: 0.0, held: None }
    }

    pub(super) fn over(win: Win, t: f64, held: Option<SendHeld>) -> SendProbe {
        SendProbe { win, t, held }
    }

    pub fn held(&self) -> Option<SendHeld> {
        self.held
    }

    pub fn into_shell(self) -> Shell {
        self.win.shell
    }

    pub fn press(&mut self) -> bool {
        let Some(U3Confirm::Send { count }) = self.win.ux.u3.confirm.clone() else { return false };
        self.win.send_go(count, self.t);
        true
    }

    pub fn sheet(&self) -> SendSheet {
        match &self.win.ux.u3.confirm {
            Some(U3Confirm::Send { count }) => SendSheet::Batch { count: *count, sending: self.win.ux.u3.sending.is_some(), gas: self.win.shell.gas.filter(|(n, _)| n == count).map(|(_, g)| g) },
            Some(U3Confirm::NotSent { count, why, next, raw }) => SendSheet::NotSent { count: *count, why: why.clone(), next: next.clone(), raw: raw.clone() },
            Some(U3Confirm::NoEstimate { count, raw, .. }) => SendSheet::NoEstimate { count: *count, raw: raw.clone() },
            Some(_) => SendSheet::Other,
            None => SendSheet::Closed,
        }
    }

    pub fn drawn(&mut self, ctx: &egui::Context) -> Vec<String> {
        self.t += 0.1;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 760.0));
        let input = egui::RawInput { screen_rect: Some(screen), time: Some(self.t), ..Default::default() };
        let win = &mut self.win;
        let out = ctx.run_ui(input, |ui| win.draw(ui));
        texts_of(&out).into_iter().map(|d| d.text).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendSheet {
    Closed,
    Batch { count: usize, sending: bool, gas: Option<u64> },
    NotSent { count: usize, why: String, next: String, raw: String },
    NoEstimate { count: usize, raw: String },
    Other,
}

pub struct KitProbe {
    win: Win,
    t: f64,
}

impl KitProbe {
    pub fn new(shell: Shell, on: bool) -> KitProbe {
        let mut ux = Ux::default();
        ux.wizard_asked = true;
        ux.u3.kit_addressed = on;
        let mut win = fresh_win(shell, Typed::default(), ux);
        win.faults_told = usize::MAX;
        KitProbe { win, t: 0.0 }
    }

    pub fn shell(&mut self) -> &mut Shell {
        &mut self.win.shell
    }

    pub fn lands(&mut self, ctx: &egui::Context) -> bool {
        self.win.ux.asked.push(super::Asked { kind: crate::task::Kind::Kit, word: super::task_key(crate::task::Kind::Kit), rail: true });
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 760.0));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while self.win.ux.asked.iter().any(|a| a.kind == crate::task::Kind::Kit) && std::time::Instant::now() < until {
            self.t += 0.1;
            let input = egui::RawInput { screen_rect: Some(screen), time: Some(self.t), ..Default::default() };
            let win = &mut self.win;
            let _ = ctx.run_ui(input, |ui| win.draw(ui));
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        self.win.ux.u3.kit_addressed
    }
}

pub struct UnseenProbe {
    win: Win,
    t: f64,
    frame: eframe::Frame,
}

impl UnseenProbe {
    pub fn new(shell: Shell) -> UnseenProbe {
        let mut ux = Ux::default();
        ux.wizard_asked = true;
        let mut win = fresh_win(shell, Typed::default(), ux);
        win.faults_told = usize::MAX;
        UnseenProbe { win, t: 0.0, frame: eframe::Frame::_new_kittest() }
    }

    pub fn pass(&mut self, ctx: &egui::Context, step: f64) {
        self.t += step;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 760.0));
        let input = egui::RawInput { screen_rect: Some(screen), time: Some(self.t), ..Default::default() };
        let (win, frame) = (&mut self.win, &mut self.frame);
        let _ = ctx.run_ui(input, |ui| eframe::App::logic(win, ui.ctx(), frame));
    }

    pub fn drawn(&mut self, ctx: &egui::Context, step: f64) {
        self.t += step;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 760.0));
        let input = egui::RawInput { screen_rect: Some(screen), time: Some(self.t), ..Default::default() };
        let win = &mut self.win;
        let _ = ctx.run_ui(input, |ui| win.draw(ui));
    }

    pub fn shell(&mut self) -> &mut Shell {
        &mut self.win.shell
    }
}

pub struct PathFrame {
    pub ask: Vec<(&'static str, crate::platform::Pick)>,
    pub take: Vec<&'static str>,
    pub answer: bool,
}

pub struct PathRead {
    pub took: Vec<(&'static str, Option<String>)>,
    pub faults: Vec<crate::fault::Fault>,
    pub open: bool,
}

pub fn probe_paths(ctx: &egui::Context, shell: Shell, asker: crate::platform::Asker, answer: &mut dyn FnMut(), frames: Vec<PathFrame>) -> (Shell, Vec<PathRead>) {
    let mut ux = Ux::default();
    ux.wizard_asked = true;
    let mut win = fresh_win(shell, Typed::default(), ux);
    win.asker = asker;
    win.faults_told = usize::MAX;
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(W, H));
    let site = |n: &str| egui::Id::new(("zikaron-probe-path", n));
    let mut t = 0.0;
    let mut out = Vec::new();
    for f in frames {
        if f.answer {
            answer();
            while win.shell.tasks.in_flight(crate::task::Kind::Path) && !win.shell.tasks.finished_in_flight(crate::task::Kind::Path) {
                std::thread::yield_now();
            }
        }
        t += 0.1;
        let input = egui::RawInput { screen_rect: Some(screen), time: Some(t), ..Default::default() };
        let mut took = Vec::new();
        let _ = ctx.run_ui(input, |ui| {
            let c = &ui.ctx().clone();
            if c.current_pass_index() == 0 {
                for (n, kind) in &f.ask {
                    let _ = path_answer(c, site(n), true, *kind);
                }
            }
            win.draw(ui);
        });
        let input = egui::RawInput { screen_rect: Some(screen), time: Some(t + 0.05), ..Default::default() };
        t += 0.05;
        let _ = ctx.run_ui(input, |ui| {
            let c = &ui.ctx().clone();
            win.draw(ui);
            if c.current_pass_index() == 0 {
                for n in &f.take {
                    took.push((*n, path_answer(c, site(n), false, crate::platform::Pick::File)));
                }
            }
        });
        out.push(PathRead { took, faults: win.shell.faults.clone(), open: win.shell.tasks.in_flight(crate::task::Kind::Path) });
    }
    (win.shell, out)
}

pub struct RangReading {
    pub toast: Option<String>,
    pub tone: Option<zikaron_ui::toast::Tone>,
    pub attention: bool,
}

pub struct Drawn {
    pub text: String,
    pub rect: egui::Rect,
    pub rows: usize,
    pub row_chars: Vec<usize>,
    pub baseline: f32,
}

pub struct WizFrame {
    pub step: String,
    pub texts: Vec<Drawn>,
    pub check: usize,
}

pub(super) fn check_points(o: &egui::FullOutput) -> usize {
    let ok = c(C::Ok);
    let mut most = 0usize;
    let mut look = |s: &egui::Shape| {
        if let egui::Shape::Path(p) = s {
            if !p.closed && p.stroke.color == egui::epaint::ColorMode::Solid(ok) {
                most = most.max(p.points.len());
            }
        }
    };
    for cl in &o.shapes {
        match &cl.shape {
            egui::Shape::Vec(v) => v.iter().for_each(&mut look),
            s => look(s),
        }
    }
    most
}

pub(super) fn texts_of(out: &egui::FullOutput) -> Vec<Drawn> {
    out.shapes
        .iter()
        .filter_map(|c| match &c.shape {
            egui::Shape::Text(s) => Some(Drawn {
                text: s.galley.job.text.clone(),
                rect: s.visual_bounding_rect(),
                rows: s.galley.rows.len(),
                row_chars: s.galley.rows.iter().map(|r| r.glyphs.len()).collect(),
                baseline: s.pos.y + s.galley.rows.first().and_then(|r| r.glyphs.first()).map(|g| g.pos.y).unwrap_or(0.0),
            }),
            _ => None,
        })
        .collect()
}

#[derive(Clone, Debug)]
pub struct DropReading {
    pub route: String,
    pub sheet: Option<u8>,
    pub taken: Option<String>,
    pub name: String,
    pub verify_path: String,
    pub verify_file: String,
    pub check_file: String,
    pub check_terms: String,
    pub faults: Vec<String>,
    pub toast: Option<String>,
    pub page_drops: bool,
}

pub(super) fn drop_reading(ctx: &egui::Context, win: &Win) -> DropReading {
    DropReading {
        route: zikaron_ui::probe::route_drawn(ctx),
        sheet: win.ux.u3.new_anchor,
        taken: win.shell.content.as_ref().map(|c| c.subject.clone()),
        name: win.typed.work_note.clone(),
        verify_path: win.typed.vf_path.clone(),
        verify_file: win.typed.vf_file.clone(),
        check_file: win.typed.ck_file.clone(),
        check_terms: win.typed.ck_terms.clone(),
        faults: win.shell.faults.iter().filter_map(|f| f.which()).map(|k| k.as_str().to_string()).collect(),
        toast: win.toasts.showing().map(|s| s.to_string()),
        page_drops: win.ux.page_drops,
    }
}

pub struct WizardExit {
    pub before: String,
    pub opened: bool,
    pub after: String,
    pub offered: bool,
    pub still_open: bool,
    pub asked: bool,
    pub asked_drawn: bool,
    pub words_dropped: bool,
    pub wiz_from: String,
    pub place_after: String,
}

#[derive(Clone, Debug, Default)]
pub struct WizardBack {
    pub pressed_on_check: bool,
    pub step_after_check: String,
    pub checking_after: bool,
    pub same_words: bool,
    pub pressed_on_words: bool,
    pub step_after_words: String,
}

#[derive(Clone, Debug, Default)]
pub struct WizardAdopt {
    pub key_drawn: bool,
    pub sheet_drawn: bool,
    pub adopt_pressed: bool,
    pub step_after: String,
    pub done_after: bool,
    pub next_drawn_after: bool,
    pub key_drawn_after: bool,
    pub toast: Option<String>,
    pub refused: Option<(String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct LangPick {
    pub drawn: bool,
    pub before: String,
    pub after: String,
    pub machine_after: String,
    pub still_up: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WorkPick {
    pub drawn: Vec<String>,
    pub after_grey: (String, bool),
    pub after_open: (String, bool),
}

#[derive(Clone, Debug, Default)]
pub struct SegTab {
    pub pressed: bool,
    pub entry_before: u64,
    pub entry_after: u64,
    pub route: String,
    pub page: String,
    pub history_empty: bool,
    pub scroll_before: f32,
    pub scroll_after: f32,
}

#[derive(Default)]
pub struct RelicenseSign {
    pub scroll_before: f32,
    pub confirm_pressed: bool,
    pub go_pressed: bool,
    pub signed: bool,
    pub frames_to_sign: usize,
    pub scroll_after: f32,
    pub texts: Vec<Drawn>,
    pub scroll_again: f32,
}

#[derive(Default)]
pub struct GrantEnd {
    pub live: Vec<String>,
    pub days: Vec<String>,
    pub off_lasts: [String; 3],
    pub off_open: bool,
    pub lasts: [String; 3],
    pub from: String,
    pub to: String,
    pub open_after: bool,
    pub to_then: String,
    pub picture: Option<Picture>,
}

#[derive(Clone, Debug, Default)]
pub struct CliSheet {
    pub days_typed: String,
    pub over_said: bool,
    pub days_fixed: String,
    pub expiry_said: bool,
    pub never_on: bool,
    pub days_while_never: String,
    pub quiet_while_never: bool,
}

#[derive(Clone, Debug, Default)]
pub struct TypedUnder {
    pub bare: usize,
    pub sheet_up: bool,
    pub pressed: bool,
    pub under: usize,
    pub locked: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WizPinTyped {
    pub first: Vec<usize>,
    pub asked_again: bool,
    pub second: Vec<usize>,
    pub vault: Option<crate::shell::Vault>,
    pub next_drawn: bool,
    pub after: Option<crate::nav::Step>,
    pub cover_lang: Option<(crate::lang::Lang, crate::lang::Lang)>,
}

#[derive(Clone, Debug, Default)]
pub struct IdMenuPress {
    pub pressed: bool,
    pub wish: Option<String>,
    pub flying: Vec<String>,
}

#[derive(Default)]
pub struct BackupRun {
    pub pressed: bool,
    pub frames: Vec<BackupFrame>,
    pub open_after_esc: Option<bool>,
    pub open_after_back: Option<bool>,
    pub open_after: bool,
    pub trouble: Option<crate::fault::Fault>,
    pub picture: Option<Picture>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BackupFrame {
    pub open: bool,
    pub running: bool,
    pub stage: Option<u8>,
    pub words: Vec<String>,
    pub n: usize,
}

#[derive(Clone, Debug, Default)]
pub struct AnnotateTarget {
    pub from_detail: String,
    pub cancelled: bool,
    pub wrote_first: bool,
    pub after_write: String,
    pub closed: bool,
    pub reopened: bool,
    pub reopened_names: String,
    pub none_shown: bool,
    pub after_pick: String,
    pub after_none: String,
    pub wrote_second: bool,
}

#[derive(Clone, Debug, Default)]
pub struct GateAside {
    pub key_drawn: bool,
    pub sheet: Vec<String>,
    pub confirmed: bool,
    pub vault: Option<crate::shell::Vault>,
    pub wizard: Option<crate::nav::Step>,
    pub trouble: Option<crate::fault::Fault>,
}

#[derive(Clone, Debug, Default)]
pub struct GateReset {
    pub pressed: bool,
    pub vault: Option<crate::shell::Vault>,
    pub wizard: Option<crate::nav::Step>,
}

#[derive(Clone, Debug)]
pub struct GateColumn {
    pub window_h: f32,
    pub group_top: f32,
    pub title_ink_bottom: f32,
    pub cells: egui::Rect,
    pub said: Option<egui::Rect>,
    pub forgot: egui::Rect,
    pub own_key: egui::Rect,
}

#[derive(Clone, Debug, Default)]
pub struct RailWalk {
    pub item: String,
    pub pressed: bool,
    pub entered: String,
    pub link: Option<String>,
    pub detail: Option<String>,
    pub out: Option<String>,
    pub rail_again: Option<String>,
    pub from_elsewhere: Option<String>,
    pub forward: Option<String>,
}
