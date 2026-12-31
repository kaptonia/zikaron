pub mod act;
pub mod alerts;
pub mod answer;
mod asks;
mod cards;
pub mod checks;
pub mod deals;
pub mod facts;
pub mod files;
pub mod holds;
pub mod keep;
pub mod lookout;
pub mod kits;
mod pages;
pub mod record_code;
pub mod scan;
pub mod setup;
pub mod options;
mod selves;
mod stored;
mod turning;
pub mod turnover;
mod upkeep;
mod upstreams;
pub mod words;

use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

use zikaron::json::Value;

use self::answer::{applied_out, fault_out, landed_out, line_out, Asked};
use self::files::Rooms;
use crate::action::{Action, Applied, RotateStep};
use crate::fault::Fault;
use crate::landing::{Back, OnOk};
use crate::lang::{Key, Lang};
use crate::shell::Shell;
use crate::shown::said::{self, Line};
use crate::shown::{b, len, list, obj, opt, s};
use crate::task::{Done, Kind, Outcome};
use crate::turn::{self, Beat, Card, Open};

pub use self::pages::PAGES;

pub const WAKE_BUSY_MS: u64 = 100;

pub type Wake = Arc<dyn Fn() + Send + Sync>;

pub struct Start {
    pub root: String,
    pub lang: Option<Lang>,
    pub now_ms: u64,
}

#[derive(Default)]
struct On {
    page: String,
    card: Option<Card>,
}

pub struct Hand {
    pub shell: Shell,
    rooms: Rooms,
    beat: Beat,
    last_input: f64,
    on: On,
    cards: cards::Cards,
    quiet: cards::Quiet,
    asks: asks::Asks,
    turnover: turnover::Turnover,
    upkeep: upkeep::Upkeep,
    watch: Option<lookout::Watch>,
    news: Vec<lookout::Note>,
    crossings: Vec<(String, u64, String)>,
    moving: Option<((u64, u64, usize), Result<Option<usize>, String>)>,
    was_open: bool,
    faults_told: usize,
    answered: Vec<Fault>,
    asked: BTreeMap<Kind, Asked>,
    lines: Vec<(Option<Kind>, Line)>,
    send: Option<usize>,
    deleting: Option<String>,
    pin: Option<Receiver<Result<(), Fault>>>,
    backup: Option<stored::Backup>,
    key: Option<stored::KeyFile>,
    keep: keep::Keep,
    wake: Wake,
    misses: Vec<String>,
    held: Option<(String, u64)>,
}

fn secs(ms: u64) -> f64 {
    ms as f64 / 1000.0
}

pub fn strangers(words: &[String]) -> Vec<bool> {
    let mut held: [crate::secret::Secret; crate::family::WORDS] = std::array::from_fn(|_| crate::secret::Secret::new());
    for (cell, w) in held.iter_mut().zip(words) {
        cell.push_str(w);
    }
    crate::cryptx::strangers(&held).into_iter().take(words.len()).collect()
}

pub fn pin_trouble(pin: &str) -> Option<&'static str> {
    let why = crate::keybox::pin_trouble(pin)?;
    Some(if why == crate::keybox::PinTrouble::Shape { "PinRules" } else { "PinTooSimple" })
}

pub fn boot(start: &Start, wake: Wake) -> Result<Hand, String> {
    let rooms = Rooms::under(&start.root)?;
    rooms.settle()?;
    if cfg!(target_os = "android") {
        files::clear_opened(&std::env::temp_dir());
    }
    zikaron_os::set_user_home(&rooms.home())?;
    crate::platform::hosted::set_outbox(&rooms.outbox().display().to_string())?;
    if !crate::originals::set_room(rooms.originals()) {
        return Err(format!("the originals already have another place: {}", rooms.originals().display()));
    }
    crate::originals::sweep();
    let settled = crate::home::settle_machine();
    if let Some(l) = start.lang {
        crate::lang::set(l);
    }
    let mut shell = Shell::boot(zikaron_ui::skin::Dressed { found: zikaron_ui::fonts::Found::none(), missing: Vec::new() });
    if let Err(f) = settled {
        shell.faults.push(f);
    }
    shell.tasks.wake_with(Some(wake.clone()));
    shell.door_off = true;
    crate::shown::words::name_by_content();
    shell.documents = rooms.kept().display().to_string();
    crate::action::start(&mut shell);
    if let Some(l) = shell.speaks() {
        crate::lang::set(l);
    }
    crate::when::set(crate::when::chosen(shell.settings.zone));
    let upkeep = upkeep::Upkeep::boot(&mut shell);
    let now = secs(start.now_ms);
    shell.resumed_at = now;
    let lines = crate::home::moved_unsaid().map(|was| (None, said::moved_from(&was))).into_iter().collect();
    Ok(Hand {
        shell,
        rooms,
        beat: Beat::starting(now),
        last_input: now,
        on: On::default(),
        cards: cards::Cards::default(),
        quiet: cards::Quiet::default(),
        asks: asks::Asks::default(),
        turnover: turnover::Turnover::default(),
        upkeep,
        watch: None,
        news: Vec::new(),
        crossings: Vec::new(),
        moving: None,
        was_open: false,
        faults_told: 0,
        answered: Vec::new(),
        asked: BTreeMap::new(),
        lines,
        send: None,
        deleting: None,
        pin: None,
        backup: None,
        key: None,
        keep: keep::Keep::default(),
        wake,
        misses: Vec::new(),
        held: None,
    })
}

#[derive(Default)]
pub struct Turned {
    pub wake_ms: Option<u64>,
    pub changed: bool,
    pub locked: bool,
    pub applied: Vec<Value>,
    pub landed: Vec<Value>,
    pub lines: Vec<Value>,
    pub pin: Option<Value>,
    pub send: Option<usize>,
    pub upgrade: bool,
    pub rotation: bool,
    pub notify: Vec<Value>,
    pub watch_off: bool,
}

impl Turned {
    pub fn says(&self) -> bool {
        self.changed || self.locked || self.pin.is_some() || self.send.is_some() || !self.applied.is_empty() || !self.landed.is_empty() || !self.lines.is_empty() || !self.notify.is_empty() || self.watch_off
    }

    pub fn out(&self) -> Value {
        obj(vec![
            ("applied", list(&self.applied, Value::clone)),
            ("changed", b(self.changed)),
            ("landed", list(&self.landed, Value::clone)),
            ("lines", list(&self.lines, Value::clone)),
            ("locked", b(self.locked)),
            ("pin", opt(self.pin.clone(), |v| v)),
            ("notify", list(&self.notify, Value::clone)),
            ("rotation", b(self.rotation)),
            ("send", opt(self.send, len)),
            ("upgrade", b(self.upgrade)),
            ("watchOff", b(self.watch_off)),
            ("wakeMs", opt(self.wake_ms, crate::shown::n)),
        ])
    }
}

impl Hand {
    fn say(&mut self, of: Option<Kind>, lines: impl IntoIterator<Item = Line>) {
        self.lines.extend(lines.into_iter().map(|l| (of, l)));
    }

    fn forget(&mut self) {
        self.on = On::default();
        self.cards = cards::Cards::default();
        self.quiet = cards::Quiet::default();
        self.asks = asks::Asks::default();
        self.send = None;
        self.held = None;
    }

    pub fn touch(&mut self, now_ms: u64) -> bool {
        let now = secs(now_ms);
        let locked = self.shell.idle_tick(self.last_input, now);
        self.last_input = now;
        if locked {
            self.forget();
        }
        locked
    }

    fn deleting_of(&self, a: &Action) -> Option<String> {
        let Action::DeleteIdentity { id, .. } = a else { return None };
        self.shell.identities.as_ref().map(|_| crate::shown::seen(&self.shell).id_name(id))
    }

    fn told(&mut self, a: &Applied, asked: bool) {
        said::settle(&mut self.shell, a);
        let deleted = if matches!(a, Applied::IdentityDeleted { .. }) { self.deleting.take() } else { None };
        match a {
            Applied::Trouble(f) if asked => self.answered.push(f.clone()),
            Applied::RecordedBatch { stopped: Some(_), .. } | Applied::HeldPartly { .. } => self.faults_told = self.shell.faults.len(),
            Applied::LockedUp => self.forget(),
            _ => {}
        }
        if let Applied::RecordedBatch { ids, stopped, .. } = a {
            for folder in self.keep.recorded(ids, stopped.as_ref()) {
                let _ = self.rooms.done(&folder);
            }
        } else if !matches!(a, Applied::Trouble(_) | Applied::Gas { .. }) {
            let line = here_said(a).or_else(|| said::applied(a, &said::Ctx { deleted, ..said::Ctx::of(&self.shell) }));
            self.say(None, line);
        }
        self.cards.told(a);
        self.kept_told(a);
        self.kits_told(a);
        self.key_named(a);
        if matches!(a, Applied::BackupRestored(_)) {
            (self.backup, self.key) = (None, None);
            self.tidy_records();
        }
        if said::next_of(a) == Some(crate::action::Next::Send) && !matches!(a, Applied::Upgraded { .. }) {
            self.send = Some(self.shell.sendable_here()).filter(|n| *n > 0);
        }
    }

    fn step_of_the_walk(&mut self) -> Applied {
        self.beat.upgrade_auto = true;
        for k in crate::upgradex::WALKED {
            self.shell.failed.remove(&k);
        }
        let now = self.last_input;
        let got = match turn::upgrade_step(&self.shell, &mut self.beat, now) {
            Some(a) => crate::action::apply(&mut self.shell, a),
            None => Applied::UpgradeWalked { stage: self.shell.upgrade.as_ref().map(|x| x.as_str().to_string()).unwrap_or_default(), queued: self.shell.queue.len(), wait: self.beat.upgrade_auto },
        };
        if matches!(got, Applied::Trouble(_)) {
            self.beat.upgrade_auto = false;
        }
        got
    }

    fn take(&mut self, a: Action, asked: Asked) -> Applied {
        if let Some(name) = self.deleting_of(&a) {
            self.deleting = Some(name);
        }
        let backup = self.backup_before(&a);
        let key = self.key_before(&a);
        if matches!(a, Action::ExportKit { .. }) {
            self.shell.kit = None;
        }
        let recorded = match &a {
            Action::RecordWork { files, .. } => Some(files.clone()),
            _ => None,
        };
        let marks = self.cards.before(self.on.card, &a, &self.shell);
        self.asks.revoke_before(&a);
        self.sides_before(&a);
        self.update_before(&a);
        let revokes = matches!(a, Action::Revoke { .. });
        let pointed = self.pointed_before(&a);
        let got = match a {
            Action::Upgrade => self.step_of_the_walk(),
            a => crate::action::apply(&mut self.shell, a),
        };
        if let Applied::Started(k) = got {
            if let Some(files) = recorded.filter(|_| k == Kind::Record) {
                self.keep.writes(&files);
            }
            self.asked.insert(k, asked);
            if backup.is_some() {
                self.shell.backup_made = None;
                self.backup = backup;
            }
            if key.is_some() {
                self.key = key;
            }
        }
        self.cards.after(marks, &got);
        self.update_after(&got);
        if revokes {
            self.asks.revoke_told(&got, false);
        }
        self.told(&got, true);
        self.let_go_of(pointed);
        got
    }

    pub fn act(&mut self, st: &Value) -> Value {
        if let Some(f) = act::text_trouble(st) {
            return applied_out(&self.shell, &Applied::Trouble(f), &Asked::default());
        }
        match act::of(st, &self.shell, &self.rooms) {
            Ok(Action::RecordWork { files, .. }) if !files.iter().all(|p| self.keep.takes(p)) => answer::refused_out(act::not_taken("RecordWork")),
            Ok(Action::BumpFee { tx, cap }) if self.shell.tasks.in_flight(Kind::Anchor) => {
                self.held = Some((tx, cap));
                applied_out(&self.shell, &Applied::Started(Kind::Anchor), &Asked { from: Some(Kind::Anchor), ..Asked::default() })
            }
            Ok(a) => {
                let asked = Asked::of(&a, st);
                let got = self.take(a, asked.clone());
                if let Applied::Started(k) = got {
                    if let Some(x) = self.asked.get_mut(&k) {
                        x.from = Some(k);
                    }
                }
                applied_out(&self.shell, &got, &asked)
            }
            Err(e) => answer::refused_out(e),
        }
    }

    pub fn check_pin(&mut self, pin: crate::secret::Secret) -> Result<(), String> {
        if self.pin.is_some() || self.shell.tasks.in_flight(Kind::Vault) {
            return Err("a passcode check or another keybox task is already running".to_string());
        }
        let (tx, rx) = std::sync::mpsc::channel();
        crate::task::start_named("check-pin", move || {
            let _ = tx.send(crate::keybox::check_pin(pin.expose()));
        })
        .map_err(|e| e.to_string())?;
        self.pin = Some(rx);
        Ok(())
    }

    fn pin_landed(&mut self) -> Option<Value> {
        let got = match self.pin.as_ref()?.try_recv() {
            Ok(got) => got,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(Fault::known(crate::fault::Known::OutcomeLost, "check-pin".to_string())),
        };
        self.pin = None;
        self.shell.reread_vault();
        if !self.shell.unlocked() {
            self.shell.after_lock();
            self.forget();
        }
        let left = crate::keybox::tries_left().ok();
        Some(obj(vec![("ok", b(got.is_ok())), ("left", opt(left, crate::shown::n)), ("vault", s(self.shell.vault.as_str())), ("fault", opt(got.err().as_ref(), fault_out))]))
    }

    pub fn aside_plan(&self) -> Value {
        match crate::home::aside_plan() {
            Ok(p) => obj(vec![("ok", b(true)), ("moves", s(p.machine.display().to_string())), ("keeps", opt(p.kept, |k| s(k.display().to_string())))]),
            Err(f) => obj(vec![("ok", b(false)), ("fault", fault_out(&f))]),
        }
    }

    pub fn gate_card(&self, recover: bool, reseal: bool) -> &'static str {
        crate::shown::seen(&self.shell).gate(recover, reseal).map_or("none", |g| g.kind)
    }

    pub fn scan(&mut self, text: &str, want: &str) -> Result<Value, String> {
        let want = scan::Want::of(want).ok_or_else(|| format!("not a kind to look for: {want}"))?;
        let got = scan::see(&self.shell, text, want);
        if got == Ok(scan::Seen::Reading) {
            scan::read_first(&mut self.shell);
        }
        Ok(scan::out(&got))
    }

    pub fn read_code(&mut self, text: &str) -> Value {
        let text: String = text.split_whitespace().collect();
        let Ok(read) = zikaron_glue::recordcode::decode(&text) else { return scan::out(&Err(scan::No::Record)) };
        self.forget_code();
        let goes_on = matches!(read.belongs, zikaron_glue::recordcode::Belongs::Yes { .. });
        let room = match self.rooms.room("pick").and_then(|room| record_code::lay(&read, &room).map(|()| room)) {
            Ok(room) => room,
            Err(e) => return answer::refused_out(e),
        };
        scan::read_first(&mut self.shell);
        self.asks.code = Some(asks::Code { read, room: room.clone() });
        if goes_on {
            let _ = record_code::check(&mut self.shell, &room);
        }
        obj(vec![("kind", s("record"))])
    }

    pub fn check_code(&mut self) -> bool {
        let Some(room) = self.asks.code.as_ref().map(|c| c.room.clone()) else { return false };
        matches!(record_code::check(&mut self.shell, &room), Applied::Started(_))
    }

    pub fn code_of(&self, id: &str) -> Value {
        record_code::shown(&self.shell, id)
    }

    pub fn room(&self, kind: &str) -> Result<String, String> {
        self.rooms.room(kind)
    }

    pub fn done(&self, path: &str) -> Result<(), String> {
        self.rooms.done(path)
    }

    fn landed(&mut self, landed: Vec<Outcome>, out: &mut Turned) {
        let withdrawn = said::withdrawn(&landed);
        self.say(None, withdrawn);
        for o in landed.iter().filter(|o| !o.stale) {
            if let Ok(Done::Bridges { shown, .. }) = &o.result {
                let mut lines: Vec<Line> = shown.arrived.iter().map(|to| said::bridge_arrived(&self.shell, *to)).collect();
                lines.extend(shown.reverted.iter().map(|tx| said::fault(&self.shell, &Fault::known(crate::fault::Known::BridgeReverted, tx.clone()), false)));
                self.say(Some(o.kind), lines);
                let here: Vec<String> = shown.rows.iter().flatten().map(|r| r.flow.id.clone()).collect();
                let over: Vec<_> = self.crossings.iter().filter(|(id, to, _)| shown.arrived.contains(to) && !here.contains(id)).cloned().collect();
                self.news.extend(over.iter().map(|(id, to, amount)| lookout::arrived_note(&self.shell, id, *to, amount)));
            }
        }
        for o in landed {
            match crate::landing::of(o.kind).ok {
                _ if o.renoded => continue,
                OnOk::Back(Back::Gate) if o.result.is_err() => {}
                OnOk::Back(_) => continue,
                _ => {}
            }
            let Some(asked) = self.asked.remove(&o.kind) else { continue };
            if o.stale {
                out.landed.push(answer::over_out(asked.from, None));
                continue;
            }
            out.landed.push(landed_out(&self.shell, &o, &asked));
            if matches!(o.result, Ok(Done::Submitted { .. })) {
                self.asked.insert(o.kind, Asked { from: None, late: true, ..asked });
                continue;
            }
            match &o.result {
                Err(f) => self.answered.push(f.clone()),
                Ok(d) if said::send_failed(d).is_some() || stored::waits_for_the_host(d) || crate::landing::of(o.kind).ok == OnOk::Quiet => {}
                Ok(d) => {
                    let line = here_landed(d).or_else(|| said::landed(d, &said::Ctx::of(&self.shell)));
                    self.say(Some(o.kind), line);
                }
            }
        }
    }

    fn resend_held(&mut self, out: &mut Turned) {
        let Some((tx, cap)) = self.held.clone() else { return };
        let Some(now) = turn::bump(&self.shell, &tx, cap) else { return };
        self.held = None;
        let from = Some(Kind::Anchor);
        match now {
            turn::Bump::Go => {
                let got = self.take(Action::BumpFee { tx, cap }, Asked { from, ..Asked::default() });
                if let Applied::Trouble(f) = &got {
                    out.landed.push(answer::over_out(from, Some(f)));
                }
            }
            turn::Bump::Ask => out.landed.push(answer::over_out(from, Some(&Fault::known(crate::fault::Known::CapBelow, tx)))),
            turn::Bump::Gone => out.landed.push(answer::over_out(from, None)),
        }
    }

    fn came_back(&mut self, out: &mut Turned) {
        let mut back: Vec<(Kind, Applied)> = Vec::new();
        for k in Kind::ALL.into_iter().filter(|k| crate::landing::goes_back(*k, Back::Said)) {
            if let Some(a) = self.shell.said.remove(&k) {
                back.push((k, a));
            }
        }
        back.extend(self.shell.vault_said.take().map(|a| (Kind::Vault, a)));
        back.extend(self.shell.gate_said.take().map(|a| (Kind::Gate, a)));
        for (k, a) in back {
            if k == Kind::Gate {
                self.asks.revoke_told(&a, true);
            }
            let asked = self.asked.remove(&k);
            if let Applied::Started(next) = a {
                if let Some(asked) = asked {
                    self.asked.insert(next, asked);
                }
                continue;
            }
            if k == Kind::Gas && asked.is_none() {
                continue;
            }
            self.told(&a, asked.is_some());
            out.applied.push(applied_out(&self.shell, &a, &asked.unwrap_or_default()));
        }
    }

    fn tell_faults(&mut self) {
        let n = self.shell.faults.len();
        let shut = self.shell.vault.gate_up();
        let mut answered = std::mem::take(&mut self.answered);
        for f in &self.shell.faults[self.faults_told.min(n)..] {
            if let Some(at) = answered.iter().position(|x| x == f) {
                answered.remove(at);
                continue;
            }
            if !said::quiet(f, shut) {
                self.lines.push((None, said::fault(&self.shell, f, false)));
            }
        }
        self.faults_told = n;
    }

    fn mark(&self) -> (u64, &'static str, Vec<Kind>, Option<crate::roles::Role>, usize, (u64, u64)) {
        let sh = &self.shell;
        (sh.moved, sh.vault.as_str(), sh.tasks.flying(), sh.seat_wish, sh.queue.len(), self.keep.stamp())
    }

    fn read_here(&mut self) {
        if !self.shell.unlocked() || self.on.page.is_empty() {
            return;
        }
        for a in turn::due(&mut self.shell, &self.on.page) {
            let _ = crate::action::apply(&mut self.shell, a);
        }
    }

    pub fn turn(&mut self, now_ms: u64) -> Turned {
        let now = secs(now_ms);
        let before = self.mark();
        self.faults_told = self.shell.bound_faults(self.faults_told);
        self.beat.bumping = self.held.is_some();
        let open = Open { page: &self.on.page, card: self.on.card };
        let mut t = turn::turn(&mut self.shell, &mut self.beat, open, self.last_input, now);
        let mut out = Turned { locked: t.locked, upgrade: t.upgrade, ..Turned::default() };
        if t.locked {
            self.forget();
        }
        let any = !t.landed.is_empty();
        self.landed(std::mem::take(&mut t.landed), &mut out);
        self.came_back(&mut out);
        self.resend_held(&mut out);
        out.pin = self.pin_landed();
        self.settle_stored();
        let open_now = self.shell.unlocked();
        if open_now && !self.was_open {
            self.tidy_records();
            self.tidy_upstreams();
            self.keep.settle_next();
        }
        self.was_open = open_now;
        self.keep_turn();
        self.see_turn();
        self.side_turn();
        out.landed.extend(self.taking_turn());
        self.read_here();
        let card_in = [self.carded(now), self.seat_turn(now)].into_iter().flatten().reduce(f64::min);
        self.half_done();
        let update_in = self.update_turn();
        out.rotation = t.rotation && self.cards.walked();
        if self.watch.is_some() {
            let seen = crate::shown::seen(&self.shell);
            self.crossings = self.shell.bridge.iter().flat_map(|x| x.rows.iter().flatten()).map(|r| (r.flow.id.clone(), r.flow.to, seen.bridge_amount(r.flow.from, &r.flow.amount))).collect();
        }
        let news = std::mem::take(&mut self.news);
        if any || self.mark() != before || !news.is_empty() || self.watch.as_ref().is_some_and(|w| w.fresh) {
            let (notes, off) = self.watch_turn(news);
            out.notify = notes.iter().map(lookout::note_out).collect();
            out.watch_off = off;
        }
        let mut rang = said::alarms(&mut self.shell);
        rang.extend(said::notices(&mut self.shell));
        self.say(None, said::rang(&rang));
        self.tell_faults();
        out.send = self.send.take().or(t.send);
        out.lines = std::mem::take(&mut self.lines).iter().map(|(of, l)| line_out(l, *of)).collect();
        out.changed = any || self.mark() != before;
        let busy = self.pin.is_some() || !self.shell.keeps.is_empty() || self.keep.busy() || self.sides().1 || self.taking() || !self.shell.tasks.flying().is_empty();
        let crossing = match turn::bridges(&self.shell) {
            crate::bridge::Reread::In(secs) if open_now && self.on.page == "settings" => Some(secs as f64),
            _ => None,
        };
        let next = [t.wake, card_in, crossing, update_in].into_iter().flatten().reduce(f64::min).map(|w| (w.max(0.0) * 1000.0) as u64);
        out.wake_ms = [busy.then_some(WAKE_BUSY_MS), next].into_iter().flatten().min();
        out
    }

    pub fn word(&mut self, lang: Lang, name: &str) -> String {
        let (text, got) = words::word(lang, name);
        if !got {
            self.misses.push(name.to_string());
        }
        text
    }

    pub fn misses(&self) -> &[String] {
        &self.misses
    }

    pub fn shown_words(&self) -> Vec<String> {
        let held = self.shell.words.clone().or_else(|| self.shell.new_words.as_ref().map(crate::identity::Fresh::words)).unwrap_or_default();
        held.iter().map(|w| w.expose().to_string()).collect()
    }

    pub fn close(&mut self) -> bool {
        if self.shell.tasks.flying().into_iter().any(|k| k.writes_local()) {
            return false;
        }
        let _ = crate::action::apply(&mut self.shell, Action::Quit);
        crate::keybox::lock();
        true
    }

    pub fn say_not_stored(&mut self) {
        self.say(None, [Line::plain(crate::lang::t(Key::BackupNotStored), said::Voice::Note)]);
    }
}

fn here_said(a: &Applied) -> Option<Line> {
    use crate::lang::{fill1, t};
    match a {
        Applied::MachineAside { .. } => Some(Line::plain(t(Key::MachineAsideHere), said::Voice::Note)),
        Applied::BackupRestored(done) => {
            let aside = if done.aside.is_empty() { "" } else { t(Key::OldDataAsideHere) };
            Some(Line::full(t(Key::SaidBackupRestored), [&said::backup_content(&done.summary), aside].iter().filter(|x| !x.is_empty()).copied().collect::<Vec<_>>().join("\n"), "", said::Voice::Note))
        }
        Applied::GrantFileExported { .. } => Some(Line::plain(t(Key::GrantPackageOut), said::Voice::Note)),
        Applied::KitDropped { kept, .. } if !kept.is_empty() => Some(Line::plain(fill1(Key::SaidKitDroppedProofsKept, &crate::shown::width::file_name(&kept[0].0)), said::Voice::Note)),
        Applied::AdoptedInPlace { entries, .. } => Some(Line::plain(fill1(Key::AdoptedHere, &entries.to_string()), said::Voice::Note)),
        _ => None,
    }
}

fn here_landed(d: &Done) -> Option<Line> {
    use crate::lang::{fill2, t};
    match d {
        Done::Kit { entries, files, .. } => Some(Line::plain(fill2(Key::KitMadeBanner, &entries.to_string(), &files.to_string()), said::Voice::Note)),
        Done::Badge(_) => Some(Line::plain(t(Key::U4BadgeMade), said::Voice::Note)),
        _ => None,
    }
}

fn walks(a: &Action) -> bool {
    matches!(a, Action::Rotate { step: RotateStep::Begin { .. } | RotateStep::Hand { .. } | RotateStep::Declare { .. } | RotateStep::Write | RotateStep::Accede { .. } | RotateStep::Sweep { .. } })
}
