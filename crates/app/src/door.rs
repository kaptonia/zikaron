use crate::action::{Action, Applied};
use crate::fault::{Fault, Known};
use crate::shell::Shell;
use crate::task::{Done, Kind, Outcome, Spawned};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use zikaron_glue::door::{Reply, Request};

pub const ORIGINALS_ALL: &str = "all";

pub const REQUEST_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

pub const ANSWER_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

struct Row {
    make: fn(&Shell, &Request) -> Result<Action, Fault>,
}

fn one(q: &Request, f: &str) -> String {
    q.one(f).unwrap_or_default().to_string()
}

const ROWS: [Row; zikaron_glue::doorverbs::HOME.len()] = [
    Row { make: |_, q| Ok(Action::Genesis { statement: one(q, "statement") }) },
    Row { make: |s, q| crate::cli_local::row("history", s, q) },
    Row { make: |s, q| crate::cli_local::row("grant", s, q) },
    Row { make: |_, q| Ok(Action::Revoke { grant: one(q, "grant"), case: one(q, "case") }) },
    Row { make: |_, q| Ok(Action::Annotate { subject: one(q, "subject"), note_md: one(q, "note") }) },
    Row { make: |_, q| Ok(Action::Retract { subject: one(q, "subject"), note_md: one(q, "note") }) },
    Row { make: |_, _| Ok(Action::SendBatch { count: 0 }) },
    Row { make: |s, q| crate::cli_local::row("kit-export", s, q) },
    Row { make: |s, q| crate::cli_local::row("kit-verify", s, q) },
    Row {
        make: |_, q| Ok(Action::ExportGrantFile { id: one(q, "grant"), to: one(q, "out"), original: one(q, "originals"), seal_to: one(q, "to"), key: None }),
    },
    Row { make: |_, q| Ok(Action::CleanExports { yes: one(q, "yes") }) },
    Row { make: |_, _| Ok(Action::FaceReread) },
    Row { make: |_, q| Ok(Action::FaceHome { chain: one(q, "chain").parse().unwrap_or(0) }) },
    Row { make: |_, q| Ok(Action::FaceAccount { platform: one(q, "platform"), handle: one(q, "handle"), note: one(q, "note") }) },
    Row {
        make: |_, q| Ok(Action::FaceKey { address: one(q, "address"), role: one(q, "role"), note: one(q, "note"), consent: one(q, "sig"), sign_here: false, pin: crate::secret::Secret::default() }),
    },
    Row { make: |_, q| Ok(Action::FaceName { name: one(q, "name") }) },
    Row { make: |_, q| Ok(Action::FaceRelease { subject: one(q, "subject") }) },
    Row { make: |_, q| Ok(Action::FaceReroot { to: one(q, "to") }) },
    Row { make: |_, q| Ok(Action::FaceOrigin { from: one(q, "from") }) },
    Row { make: |_, q| Ok(Action::FaceJoined { root: one(q, "root"), to: one(q, "to") }) },
    Row { make: |s, q| crate::cli_local::row("auto-anchor", s, q) },
    Row { make: |s, q| crate::cli_local::row("audit-every", s, q) },
    Row { make: |s, q| crate::cli_local::row("zone-set", s, q) },
    Row { make: |s, q| crate::cli_local::row("proxy-set", s, q) },
    Row { make: |s, q| crate::cli_local::row("endpoints-set", s, q) },
    Row { make: |s, q| crate::cli_local::row("cli-path", s, q) },
    Row { make: |s, q| crate::cli_local::row("key-new", s, q) },
    Row { make: |s, q| crate::cli_local::row("key-import", s, q) },
    Row { make: |s, q| crate::cli_local::row("key-list", s, q) },
    Row { make: |s, q| crate::cli_local::row("key-label", s, q) },
    Row { make: |s, q| crate::cli_local::row("identity-switch", s, q) },
    Row { make: |s, q| crate::cli_local::row("role-switch", s, q) },
    Row { make: |s, q| crate::cli_local::row("vault-backup-peek", s, q) },
    Row { make: |s, q| crate::cli_local::row("network-choose", s, q) },
    Row { make: |s, q| crate::cli_local::row("home-measure", s, q) },
    Row { make: |s, q| crate::cli_local::row("home-cap", s, q) },
    Row { make: |s, q| crate::cli_local::row("take-writer", s, q) },
    Row { make: |s, q| crate::cli_local::row("ledger-fetch", s, q) },
    Row { make: |s, q| crate::cli_local::row("adopt", s, q) },
    Row { make: |s, q| crate::cli_local::row("mirror-export", s, q) },
    Row { make: |s, q| crate::cli_local::row("home-change", s, q) },
    Row { make: |s, q| crate::cli_local::row("home-move", s, q) },
    Row { make: |s, q| crate::cli_local::row("queue-entry", s, q) },
    Row { make: |s, q| crate::cli_local::row("anchor-estimate", s, q) },
    Row { make: |s, q| crate::cli_local::row("anchor-resume", s, q) },
    Row { make: |s, q| crate::cli_local::row("anchor-bump", s, q) },
    Row { make: |s, q| crate::cli_local::row("reconcile", s, q) },
    Row { make: |s, q| crate::cli_local::row("tail-check", s, q) },
    Row { make: |s, q| crate::cli_local::row("self-check", s, q) },
    Row { make: |s, q| crate::cli_local::row("chain-list", s, q) },
    Row { make: |s, q| crate::cli_local::row("chain-test", s, q) },
    Row { make: |s, q| crate::cli_local::row("chain-add", s, q) },
    Row { make: |s, q| crate::cli_local::row("chain-remove", s, q) },
    Row { make: |s, q| crate::cli_local::row("chain-move", s, q) },
    Row { make: |s, q| crate::cli_local::row("chain-bridge", s, q) },
    Row { make: |s, q| crate::cli_local::row("chain-bridge-list", s, q) },
    Row { make: |s, q| crate::cli_local::row("rest-add", s, q) },
    Row { make: |s, q| crate::cli_local::row("rest-remove", s, q) },
    Row { make: |s, q| crate::cli_local::row("log-index-add", s, q) },
    Row { make: |s, q| crate::cli_local::row("log-index-remove", s, q) },
    Row { make: |s, q| crate::cli_local::row("rest-mode", s, q) },
    Row { make: |s, q| crate::cli_local::row("log-asks", s, q) },
    Row { make: |s, q| crate::cli_local::row("face-consent", s, q) },
    Row { make: |s, q| crate::cli_local::row("publish-set", s, q) },
    Row { make: |s, q| crate::cli_local::row("publish-check", s, q) },
    Row { make: |s, q| crate::cli_local::row("kit-copies", s, q) },
    Row { make: |s, q| crate::cli_local::row("kit-link", s, q) },
    Row { make: |s, q| crate::cli_local::row("kit-drop", s, q) },
    Row { make: |s, q| crate::cli_local::row("repo-add", s, q) },
    Row { make: |s, q| crate::cli_local::row("repo-check", s, q) },
    Row { make: |s, q| crate::cli_local::row("recheck", s, q) },
    Row { make: |s, q| crate::cli_local::row("migrate", s, q) },
    Row { make: |s, q| crate::cli_local::row("grants-migrate", s, q) },
    Row { make: |s, q| crate::cli_local::row("held-import", s, q) },
    Row { make: |s, q| crate::cli_local::row("held-list", s, q) },
    Row { make: |s, q| crate::cli_local::row("held-review", s, q) },
    Row { make: |s, q| crate::cli_local::row("held-upstream", s, q) },
    Row { make: |s, q| crate::cli_local::row("held-note", s, q) },
    Row { make: |s, q| crate::cli_local::row("review-every", s, q) },
    Row { make: |s, q| crate::cli_local::row("book-read", s, q) },
    Row { make: |s, q| crate::cli_local::row("address-remember", s, q) },
    Row { make: |s, q| crate::cli_local::row("address-forget", s, q) },
    Row { make: |s, q| crate::cli_local::row("diligence", s, q) },
    Row { make: |s, q| crate::cli_local::row("face-reseat", s, q) },
];

pub fn verbs() -> Vec<(&'static str, Vec<&'static str>)> {
    zikaron_glue::doorverbs::HOME.iter().map(|(v, fl)| (*v, zikaron_glue::doorverbs::names(fl))).collect()
}

pub struct Asked {
    pub req: Request,
    answer: Sender<Reply>,
}

pub struct Door {
    home: PathBuf,
    closer: zikaron_os::door::Closer,
    asked: Receiver<Asked>,
    came: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    listener: Option<std::thread::JoinHandle<()>>,
    in_hand: InHand,
}

type InHand = std::sync::Arc<std::sync::Mutex<Option<Sender<Reply>>>>;

impl Drop for Door {
    fn drop(&mut self) {
        self.close(None);
    }
}

impl Door {
    fn close(&mut self, doing: Option<(Doing, Reply)>) -> usize {
        self.closer.close();
        let mut told = 0;
        if let Some((d, said)) = doing {
            let _ = d.answer().send(said);
            told += 1;
        }
        let taken = std::mem::replace(&mut self.asked, std::sync::mpsc::channel().1);
        for a in taken.try_iter() {
            let _ = a.answer.send(Reply::Closed);
            told += 1;
        }
        drop(taken);
        if let Some(tx) = self.in_hand.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = tx.send(Reply::Closed);
        }
        if let Some(h) = self.listener.take() {
            let _ = h.join();
        }
        told
    }

    pub fn home(&self) -> &std::path::Path {
        &self.home
    }

    pub fn came(&self) -> usize {
        self.came.load(std::sync::atomic::Ordering::SeqCst)
    }
}

pub enum Doing {
    Record { answer: Sender<Reply>, serial: u64 },
    Kit { answer: Sender<Reply>, serial: u64 },
    Verify { answer: Sender<Reply>, serial: u64, then_to: String },
    Extract { answer: Sender<Reply>, serial: u64, verified: Box<Reply> },
    Estimate { answer: Sender<Reply>, count: usize, serial: u64 },
    Follow { answer: Sender<Reply>, req: Request, serial: Option<u64>, again: bool },
    Send { answer: Sender<Reply>, serial: u64, held: Vec<String> },
    Gate { answer: Sender<Reply>, serial: u64, verb: Option<&'static str>, args: Vec<(String, String)> },
    Walk { answer: Sender<Reply>, serial: u64, walked: crate::action::Walked },
    Clean { answer: Sender<Reply>, serial: u64 },
    Persona { answer: Sender<Reply>, serial: u64 },
    Joined { answer: Sender<Reply>, serial: u64 },
    Fresh { answer: Sender<Reply>, serial: u64, then: Box<Action>, args: Vec<(String, String)> },
    Landing { answer: Sender<Reply>, serial: u64, kind: Kind, verb: Option<&'static str>, args: Vec<(String, String)> },
    Bump { answer: Sender<Reply>, serial: u64, then: Box<Action> },
}

impl Doing {
    fn begun(&self) -> bool {
        !matches!(self, Doing::Follow { .. } | Doing::Estimate { .. } | Doing::Fresh { .. } | Doing::Bump { .. })
    }

    fn ends_by_itself(&self) -> bool {
        self.begun() && !matches!(self, Doing::Gate { .. } | Doing::Persona { .. })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cut {
    pub reads: bool,
    pub look: Option<crate::lang::Words>,
}

pub fn cut_reply(verb: &str, cut: Cut) -> Reply {
    if cut.reads {
        return Reply::Closed;
    }
    let (zh, en) = crate::lang::both(crate::lang::Key::DoorCutOff);
    let look = cut.look.unwrap_or_else(|| crate::lang::both_of(|| crate::lang::t(crate::lang::Key::DoorLookHere).to_string()));
    Reply::Refused { code: Known::OutcomeLost.as_str().to_string(), tail: verb.to_string(), network: true, zh: zh.to_string(), en: en.to_string(), own: None, landing: None, next: Some((look.zh, look.en)) }
}

pub enum Turn {
    Act(Action),
    Send { count: usize },
    Await,
    Follow,
    Walk,
}

pub type Waker = std::sync::Arc<dyn Fn() + Send + Sync>;

pub fn turn_of(shell: &Shell, q: &Request) -> Result<Turn, Fault> {
    let Some(row) = zikaron_glue::doorverbs::HOME.iter().position(|(v, _)| *v == q.verb).map(|i| &ROWS[i]) else {
        return Err(Fault::known(Known::DoorUnread, q.verb.clone()));
    };
    let act = (row.make)(shell, q)?;
    if let Action::SendBatch { .. } = act {
        if shell.queue.submitted().is_empty() && !shell.door_followed && shell.queue_uncovered_now() {
            return Ok(Turn::Follow);
        }
        let next = shell.sendable_here();
        let count = shell.queue.sendable();
        return Ok(match zikaron_seal::machine::turn(shell.machine.cli_anchor, next) {
            zikaron_seal::machine::Turn::Send => Turn::Send { count: next },
            zikaron_seal::machine::Turn::Nothing => Turn::Await,
            zikaron_seal::machine::Turn::Leave => Turn::Act(Action::SendAsked { count }),
        });
    }
    if crate::action::audit_first(shell, &act) && !shell.door_followed {
        return Ok(Turn::Follow);
    }
    if act == Action::Upgrade {
        return Ok(Turn::Walk);
    }
    Ok(Turn::Act(act))
}

pub fn refused(f: &Fault) -> Reply {
    if let Some((names, tx, block)) = f.on_chain() {
        return Reply::OnChain { names: names.clone(), tx: tx.clone(), block: *block };
    }
    let tail = f.tail_in(crate::lang::Lang::En).to_string();
    if let Some(tx) = f.out() {
        return Reply::Unheard { tx: tx.to_string(), detail: tail };
    }
    if let Some(crate::fault::Owned::NotIncluded { entry, ledger }) = f.owned_by() {
        return Reply::Noticed { entry_id: entry.clone(), ledger: ledger.clone(), tx: tail, notice: crate::sendx::NOT_INCLUDED.to_string(), withdrawn: false };
    }
    let (code, network, (zh, en)) = match f.which() {
        Some(k) => {
            let (zh, en) = crate::lang::both(f.what_key().unwrap_or(k.what()));
            (k.as_str().to_string(), f.unanswered() || k == Known::OutcomeLost, (with_evidence(zh, f.tail_in(crate::lang::Lang::Zh), true), with_evidence(en, f.tail_in(crate::lang::Lang::En), false)))
        }
        None => (f.class().as_str().to_string(), false, (f.said().to_string(), f.said().to_string())),
    };
    if let Some(r) = f.rule() {
        let (zh, en) = match f.which() {
            Some(k) => crate::lang::both(f.what_key().unwrap_or(k.what())),
            None => (f.said(), f.said()),
        };
        return Reply::RuleRefused { rule: r.rule, token: r.token.map(str::to_string), entry_id: r.entry_id.clone(), names: r.names.clone(), zh: zh.to_string(), en: en.to_string() };
    }
    let own = match f.owned_by() {
        Some(crate::fault::Owned::Reason(o)) => Some(*o),
        _ => None,
    };
    let tail = match (own, f.machine()) {
        (Some(zikaron_glue::door::Own::ChainUnread | zikaron_glue::door::Own::Face), Some(m)) => m.to_string(),
        _ => tail,
    };
    let landing = f.landing_trouble().map(|t| t.code().to_string());
    let next = Some(crate::lang::both_of(|| f.next())).filter(|w| !w.zh.is_empty() && !w.en.is_empty()).map(|w| (w.zh, w.en));
    Reply::Refused { code, tail, network, zh, en, own, landing, next }
}

pub fn face_reply(state: &crate::facex::State) -> Reply {
    let unread = |tail: String| {
        let (zh, en) = crate::lang::both(Known::FaceUnread.what());
        Reply::Refused { code: Known::FaceUnread.as_str().to_string(), tail, network: true, zh: zh.to_string(), en: en.to_string(), own: Some(zikaron_glue::door::Own::Face), landing: None, next: None }
    };
    match state {
        crate::facex::State::Read(b) => Reply::Face {
            table: String::from_utf8_lossy(&zikaron::json::canon_bytes(&b.table.value)).into_owned(),
            moment: b.moment,
            omitted: crate::chainx::face_omitted(&b.left),
        },
        crate::facex::State::Unread => unread("unread".to_string()),
        crate::facex::State::NotRead(m) => unread(crate::facex::missing_machine(m)),
    }
}

pub fn joined_reply(j: &crate::facex::Joined) -> Reply {
    let read = |p: &crate::facex::Pair| -> Result<zikaron_glue::door::ReadOf, Reply> {
        match &p.state {
            crate::facex::State::Read(b) => Ok(zikaron_glue::door::ReadOf { root: p.other.hex(), moment: b.moment, omitted: crate::chainx::face_omitted(&b.left) }),
            crate::facex::State::Unread => Err(face_reply(&p.state)),
            crate::facex::State::NotRead(m) => {
                let (zh, en) = crate::lang::both(Known::FaceUnread.what());
                Err(Reply::Refused { code: Known::FaceUnread.as_str().to_string(), tail: format!("root {} {}", p.other.hex(), crate::facex::missing_machine(m)), network: true, zh: zh.to_string(), en: en.to_string(), own: Some(zikaron_glue::door::Own::Face), landing: None, next: None })
            }
        }
    };
    match (read(&j.first), read(&j.second), j.joined()) {
        (Ok(a), Ok(b), Some(joined)) => Reply::Joined { joined, read: vec![a, b] },
        (Err(r), _, _) | (_, Err(r), _) => r,
        (Ok(_), Ok(_), None) => face_reply(&crate::facex::State::Unread),
    }
}

fn with_evidence(said: &str, evidence: &str, zh: bool) -> String {
    let evidence = evidence.trim();
    if evidence.is_empty() {
        return said.to_string();
    }
    match (zh, said.trim_end()) {
        (true, s) if s.ends_with('。') => format!("{s}{evidence}"),
        (true, s) => format!("{s}:{evidence}"),
        (false, s) if s.ends_with('.') => format!("{s} {evidence}"),
        (false, s) => format!("{s}: {evidence}"),
    }
}

const ACCEPT_AGAIN: std::time::Duration = std::time::Duration::from_millis(100);

fn wait_at(door: zikaron_os::door::Listener, asked: Sender<Asked>, wake: Option<Waker>, came: std::sync::Arc<std::sync::atomic::AtomicUsize>, in_hand: InHand) {
    use zikaron_glue::door::{put, take, Unread};
    loop {
        let mut s = match door.accept() {
            Ok(Some(s)) => s,
            Ok(None) => return,
            Err(_) => {
                std::thread::sleep(ACCEPT_AGAIN);
                continue;
            }
        };
        let _ = s.set_read_deadline(Some(REQUEST_WAIT));
        let reply = match take(&mut s) {
            Ok(bytes) => match Request::of_bytes(&bytes) {
                Some(req) => {
                    let (tx, rx) = std::sync::mpsc::channel();
                    *in_hand.lock().unwrap_or_else(|e| e.into_inner()) = Some(tx.clone());
                    let reply = if asked.send(Asked { req, answer: tx }).is_err() {
                        Reply::Closed
                    } else {
                        came.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        if let Some(w) = &wake {
                            w();
                        }
                        rx.recv().unwrap_or(Reply::Closed)
                    };
                    *in_hand.lock().unwrap_or_else(|e| e.into_inner()) = None;
                    reply
                }
                None => refused(&Fault::known(Known::DoorUnread, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::TailDoorNotForm).to_string()))),
            },
            Err(Unread::TooLarge(n)) => refused(&Fault::known(Known::DoorUnread, crate::lang::both_of(|| crate::lang::fill1(crate::lang::Key::TailDoorTooLarge, &n.to_string())))),
            Err(Unread::Short) | Err(Unread::Io(_)) => continue,
        };
        let _ = s.set_write_deadline(Some(ANSWER_WAIT));
        let _ = put(&mut s, &reply.to_bytes());
    }
}

impl Drop for Shell {
    fn drop(&mut self) {
        if let Some(mut d) = self.door.take() {
            let doing = self.door_cut();
            d.close(doing);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DoorWhy {
    TooLong,
    Refused(String),
}

impl Shell {
    pub fn door_why(&self) -> Option<DoorWhy> {
        let (home, f) = self.door_shut.as_ref()?;
        if self.door_wanted().as_ref() != Some(home) || self.door.is_some() {
            return None;
        }
        Some(if self.door_too_long { DoorWhy::TooLong } else { DoorWhy::Refused(f.tail().to_string()) })
    }

    fn door_wanted(&self) -> Option<PathBuf> {
        let writer = self.lock.as_ref().map(|l| l.mode() == crate::lock::Mode::Writer).unwrap_or(false);
        let through = self.machine.cli_path() == crate::machine::CliPath::Desktop;
        if self.door_off || !self.unlocked() || !writer || !through {
            return None;
        }
        self.home.as_ref().map(|h| h.root().to_path_buf())
    }

    pub fn door_sync(&mut self) {
        let want = self.door_wanted();
        let have = self.door.as_ref().map(|d| d.home.clone());
        if want == have {
            if want.is_none() {
                self.door_shut = None;
                self.door_place = None;
            }
            return;
        }
        let waits = |d: &Doing| matches!(d, Doing::Landing { .. }) || (self.unlocked() && d.ends_by_itself());
        if self.door_first || (!self.door_off && self.door_doing.as_ref().is_some_and(waits)) {
            return;
        }
        if let Some(mut d) = self.door.take() {
            let doing = self.door_cut();
            self.door_answered += d.close(doing);
            self.tasks.carry(None);
        }
        let Some(home) = want else {
            self.door_shut = None;
            self.door_place = None;
            return;
        };
        match self.door_open(&home) {
            Ok(d) => {
                self.door = Some(d);
                self.door_shut = None;
            }
            Err((f, long)) => {
                self.door_shut = Some((home, f));
                self.door_too_long = long;
            }
        }
    }

    fn door_cut(&mut self) -> Option<(Doing, Reply)> {
        let doing = self.door_doing.take()?;
        let said = if doing.begun() { self.door_unsure() } else { Reply::Closed };
        Some((doing, said))
    }

    fn door_unsure(&self) -> Reply {
        let (verb, args) = self.door_asked.as_ref().map(|(v, a)| (v.as_str(), a.as_slice())).unwrap_or_default();
        cut_reply(verb, crate::own::door_cut(verb, args))
    }

    fn door_moved(&self) -> bool {
        self.door.as_ref().is_some_and(|d| self.door_wanted().as_ref() != Some(&d.home))
    }

    fn door_place_for(&mut self, home: &std::path::Path) -> Result<std::path::PathBuf, Fault> {
        if let Some((h, place)) = &self.door_place {
            if h == home {
                return Ok(place.clone());
            }
        }
        let machine = crate::home::machine_dir()?;
        let place = zikaron_glue::door::place(&machine, home);
        self.door_place = Some((home.to_path_buf(), place.clone()));
        Ok(place)
    }

    fn door_open(&mut self, home: &std::path::Path) -> Result<Door, (Fault, bool)> {
        let place = self.door_place_for(home).map_err(|f| (f, false))?;
        let (listener, closer) = zikaron_os::door::listen(&place).map_err(|e| (Fault::known(Known::DoorShut, e.to_string()), zikaron_os::door::too_long(&place)))?;
        let (tx, rx) = std::sync::mpsc::channel();
        let wake = self.door_waker.clone();
        let came = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counted = came.clone();
        let in_hand: InHand = std::sync::Arc::new(std::sync::Mutex::new(None));
        let held = in_hand.clone();
        let listener = match crate::task::start_named("door", move || wait_at(listener, tx, wake, counted, held)) {
            Ok(h) => h,
            Err(e) => {
                closer.close();
                return Err((Fault::known(Known::DoorShut, e.to_string()), false));
            }
        };
        Ok(Door { home: home.to_path_buf(), closer, asked: rx, came, listener: Some(listener), in_hand })
    }

    pub fn door_turn(&mut self, landed: &[Outcome]) {
        if let Some(doing) = self.door_doing.take() {
            self.door_doing = self.door_step(doing, landed);
        }
        self.door_sync();
        while self.door_doing.is_none() {
            self.tasks.carry(None);
            let Some(a) = self.door.as_ref().and_then(|d| d.asked.try_recv().ok()) else { return };
            self.door_do(a);
            self.door_sync();
        }
    }

    fn door_do(&mut self, a: Asked) {
        let Asked { req, answer } = a;
        self.door_asked = Some((req.verb.clone(), req.args.clone()));
        let turn = match turn_of(self, &req) {
            Ok(t) => t,
            Err(f) => {
                self.door_send(&answer, refused(&f));
                return;
            }
        };
        match turn {
            Turn::Send { count } => {
                self.tasks.carry(Some(zikaron_anchor::action::fresh(Some(crate::checkedx::settled_keeper()))));
                let got = crate::action::apply(self, Action::EstimateGas { count });
                match (got, self.tasks.serial_of(Kind::Gas)) {
                    (Applied::Started(Kind::Gas), Some(serial)) => self.door_doing = Some(Doing::Estimate { answer, count, serial }),
                    (other, _) => self.door_answer(answer, other),
                }
            }
            Turn::Follow => {
                let started = crate::action::apply(self, Action::Audit);
                match (started, self.tasks.serial_of(Kind::Audit)) {
                    (Applied::Started(Kind::Audit) | Applied::Refused(Kind::Audit), Some(serial)) => self.door_doing = Some(Doing::Follow { answer, req, serial: Some(serial), again: false }),
                    _ => {
                        self.door_followed = true;
                        self.door_do(Asked { req, answer });
                        self.door_followed = false;
                    }
                }
            }
            Turn::Await => {
                if let (true, Some(serial)) = (self.tasks.in_flight(Kind::Anchor), self.tasks.serial_of(Kind::Anchor)) {
                    self.door_doing = Some(Doing::Send { answer, serial, held: Vec::new() });
                    return;
                }
                match (crate::action::await_out(self), self.tasks.serial_of(Kind::Anchor)) {
                    (Ok(Spawned::Started), Some(serial)) => self.door_doing = Some(Doing::Send { answer, serial, held: Vec::new() }),
                    (Ok(_), _) => self.door_send(&answer, refused(&Fault::known(Known::InFlight, Kind::Anchor.as_str().to_string()))),
                    (Err(f), _) => self.door_send(&answer, refused(&f)),
                }
            }
            Turn::Walk => {
                for k in crate::upgradex::WALKED {
                    self.failed.remove(&k);
                }
                self.door_walk(answer, crate::action::Walked::default());
            }
            Turn::Act(act) => {
                if crate::action::pin_wanted(&act).is_some() {
                    self.door_send(&answer, Reply::OnDesktop);
                    return;
                }
                if crate::action::face_first(&act) {
                    if let (Applied::Started(Kind::Persona), Some(serial)) = (crate::action::apply(self, Action::FaceReread), self.tasks.serial_of(Kind::Persona)) {
                        self.door_doing = Some(Doing::Fresh { answer, serial, then: Box::new(act), args: req.args.clone() });
                        return;
                    }
                }
                if let (Action::Resume | Action::BumpFee { .. }, true, Some(serial)) = (&act, self.tasks.in_flight(Kind::Anchor), self.tasks.serial_of(Kind::Anchor)) {
                    self.door_doing = Some(match act {
                        Action::Resume => Doing::Send { answer, serial, held: Vec::new() },
                        then => Doing::Bump { answer, serial, then: Box::new(then) },
                    });
                    return;
                }
                self.door_act_asked(answer, act, req.args.clone());
            }
        }
    }

    pub fn door_act(&mut self, answer: Sender<Reply>, act: Action) {
        self.door_act_asked(answer, act, Vec::new());
    }

    fn door_act_asked(&mut self, answer: Sender<Reply>, act: Action, args: Vec<(String, String)>) {
        let verb = act.verb();
        let then_to = match &act {
            Action::VerifyWork { then_to, .. } => then_to.trim().to_string(),
            _ => String::new(),
        };
        let first = crate::cli_local::answers_first(&act);
        let joins = act.reads_only() || (matches!(act, Action::ReviewVault) && !self.vault_changed);
        let again = matches!(act, Action::ReviewVault);
        self.door_acting = true;
        self.door_first = first;
        let got = crate::action::apply(self, act);
        self.door_acting = false;
        let got = if first { crate::cli_local::resumed(got) } else { got };
        let serial_of = |k: Kind| self.tasks.serial_of(k);
        match got {
            Applied::Started(Kind::Record) if serial_of(Kind::Record).is_some() => self.door_doing = serial_of(Kind::Record).map(|serial| Doing::Record { answer, serial }),
            Applied::Started(Kind::Kit) if serial_of(Kind::Kit).is_some() => self.door_doing = serial_of(Kind::Kit).map(|serial| Doing::Kit { answer, serial }),
            Applied::Started(Kind::Verify) if serial_of(Kind::Verify).is_some() => self.door_doing = serial_of(Kind::Verify).map(|serial| Doing::Verify { answer, serial, then_to }),
            Applied::Started(Kind::Gate) if serial_of(Kind::Gate).is_some() => self.door_doing = serial_of(Kind::Gate).map(|serial| Doing::Gate { answer, serial, verb: verb.filter(|_| first), args }),
            Applied::Started(Kind::Rotate) if verb == Some("migrate") && serial_of(Kind::Rotate).is_some() => self.door_doing = serial_of(Kind::Rotate).map(|serial| Doing::Landing { answer, serial, kind: Kind::Rotate, verb, args }),
            Applied::Refused(k) if joins && serial_of(k).is_some() => self.door_doing = serial_of(k).map(|serial| Doing::Landing { answer, serial, kind: k, verb, args }),
            Applied::Refused(Kind::Review) if again && serial_of(Kind::Review).is_some() => self.door_doing = serial_of(Kind::Review).map(|serial| Doing::Fresh { answer, serial, then: Box::new(Action::ReviewVault), args }),
            Applied::Started(k @ (Kind::CleanList | Kind::Clean)) if serial_of(k).is_some() => self.door_doing = serial_of(k).map(|serial| Doing::Clean { answer, serial }),
            Applied::Started(Kind::Persona) if serial_of(Kind::Persona).is_some() => self.door_doing = serial_of(Kind::Persona).map(|serial| Doing::Persona { answer, serial }),
            Applied::Started(Kind::FaceJoined) if serial_of(Kind::FaceJoined).is_some() => self.door_doing = serial_of(Kind::FaceJoined).map(|serial| Doing::Joined { answer, serial }),
            Applied::Started(Kind::Anchor) if first && serial_of(Kind::Anchor).is_some() => self.door_doing = serial_of(Kind::Anchor).map(|serial| Doing::Send { answer, serial, held: Vec::new() }),
            Applied::Started(kind) if first && serial_of(kind).is_some() => self.door_doing = serial_of(kind).map(|serial| Doing::Landing { answer, serial, kind, verb, args }),
            other if first => {
                let reply = self.local_reply(verb, &args, &other);
                if !matches!(other, Applied::Trouble(_)) {
                    self.door_told.push(other);
                }
                self.door_send(&answer, reply);
            }
            other => self.door_answer(answer, other),
        }
        if first {
            self.door_first = false;
            self.door_sync();
        }
    }

    fn door_walk(&mut self, answer: Sender<Reply>, mut walked: crate::action::Walked) {
        loop {
            match crate::action::upgrade_turn(self, &mut walked) {
                crate::action::UpTurn::Answer(got) => {
                    let reply = self.local_reply(Some("migrate"), &[], &got);
                    self.door_send(&answer, reply);
                    return;
                }
                crate::action::UpTurn::Wait(k) => {
                    if let Some(serial) = self.tasks.serial_of(k) {
                        self.door_doing = Some(Doing::Walk { answer, serial, walked });
                        return;
                    }
                }
                crate::action::UpTurn::Act(a) => match crate::action::apply(self, a) {
                    Applied::Started(k) | Applied::Refused(k) if self.tasks.serial_of(k).is_some() => {
                        self.door_doing = self.tasks.serial_of(k).map(|serial| Doing::Walk { answer, serial, walked });
                        return;
                    }
                    Applied::Trouble(f) if f.which() != Some(Known::TooEarly) => {
                        self.door_send(&answer, refused(&f));
                        return;
                    }
                    _ => {}
                },
            }
        }
    }

    fn door_send(&mut self, answer: &Sender<Reply>, r: Reply) {
        self.door_answered += 1;
        let _ = answer.send(r);
    }

    fn door_answer(&mut self, answer: Sender<Reply>, got: Applied) {
        let reply = self.door_reply(&got);
        if !matches!(got, Applied::Trouble(_)) {
            self.door_told.push(got);
        }
        self.door_send(&answer, reply);
    }

    fn door_reply(&self, got: &Applied) -> Reply {
        let wrote = |id: &str| self.door_wrote(id);
        match got {
            Applied::Genesised { id, .. }
            | Applied::Annotated(id)
            | Applied::Retracted { id, .. }
            | Applied::Recorded { id, .. }
            | Applied::Granted { id, .. }
            | Applied::Revoked { id, notice: None, .. } => wrote(id),
            Applied::Revoked { id, notice: Some(n), .. } => match self.home.as_ref() {
                Some(home) => Reply::Noticed { entry_id: id.clone(), ledger: home.dir(crate::home::Slot::Ledger).display().to_string(), tx: n.tx.clone(), notice: n.back.clone(), withdrawn: n.withdrawn },
                None => refused(&Fault::known(Known::NoHome, String::new())),
            },
            Applied::RecordedBatch { ids, stopped, .. } => self.recorded_reply(ids, stopped.as_ref()),
            Applied::SendAsked { count } => Reply::Queued { count: *count as u64 },
            Applied::Queued { id, .. } => wrote(id),
            Applied::GrantFileExported { path, files, kit_id, taken, left_out, sealed, .. } => Reply::GrantPackage { path: path.clone(), kit_id: kit_id.clone(), files: *files as u64, originals: taken.clone(), left_out: left_out.clone(), sealed: *sealed },
            Applied::Trouble(f) => refused(f),
            Applied::Refused(k) => refused(&Fault::known(Known::InFlight, k.as_str().to_string())),
            other => crate::cli_local::reply(self, None, &[], other).unwrap_or_else(|| refused(&Fault::known(Known::OutcomeLost, format!("{other:?}")))),
        }
    }

    fn local_reply(&self, verb: Option<&str>, args: &[(String, String)], got: &Applied) -> Reply {
        match got {
            Applied::Trouble(f) => refused(f),
            Applied::Refused(k) => refused(&Fault::known(Known::InFlight, k.as_str().to_string())),
            other => crate::cli_local::reply(self, verb, args, other).unwrap_or_else(|| refused(&Fault::known(Known::OutcomeLost, format!("{other:?}")))),
        }
    }

    pub fn recorded_reply(&self, ids: &[String], stopped: Option<&(usize, String, Fault)>) -> Reply {
        match (ids, stopped) {
            ([id], None) => self.door_wrote(id),
            ([], Some((_, _, f))) => refused(f),
            ([], None) => refused(&Fault::known(Known::OutcomeLost, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::TailDoorNothingCame).to_string()))),
            (ids, stopped) => {
                let Some(home) = self.home.as_ref() else { return refused(&Fault::known(Known::NoHome, String::new())) };
                let seqs = crate::ledgerx::seqs_of(home, ids);
                crate::cli_local::recorded(ids, &seqs, &home.dir(crate::home::Slot::Ledger).display().to_string(), stopped)
            }
        }
    }

    pub fn door_wrote(&self, id: &str) -> Reply {
        let Some(home) = self.home.as_ref() else {
            return refused(&Fault::known(Known::NoHome, String::new()));
        };
        let ledger = home.dir(crate::home::Slot::Ledger).display().to_string();
        match crate::ledgerx::head(home) {
            Ok(Some((seq, head))) if head.eq_ignore_ascii_case(id) => Reply::Wrote { entry_id: id.to_string(), ledger, seq },
            Ok(_) => refused(&Fault::known(Known::OutcomeLost, id.to_string())),
            Err(f) => refused(&f),
        }
    }

    fn door_step(&mut self, doing: Doing, landed: &[Outcome]) -> Option<Doing> {
        let mine = |serial: u64| landed.iter().find(|o| o.serial == serial);
        let unexpected = |k: Kind| refused(&Fault::known(Known::OutcomeLost, k.as_str().to_string()));
        match doing {
            Doing::Record { answer, serial } => {
                if mine(serial).is_none() {
                    return Some(Doing::Record { answer, serial });
                }
                match self.said.remove(&Kind::Record) {
                    Some(got) => self.door_answer(answer, got),
                    None => self.door_send(&answer, Reply::Closed),
                }
                None
            }
            Doing::Kit { answer, serial } => {
                let Some(o) = mine(serial) else { return Some(Doing::Kit { answer, serial }) };
                let reply = kit_reply(&o.result).unwrap_or_else(|| unexpected(Kind::Kit));
                self.door_send(&answer, reply);
                None
            }
            Doing::Verify { answer, serial, then_to } => {
                let Some(o) = mine(serial) else { return Some(Doing::Verify { answer, serial, then_to }) };
                let reply = match &o.result {
                    Ok(Done::Verified(v)) => verified_reply(v),
                    Ok(_) => unexpected(Kind::Verify),
                    Err(f) => refused(f),
                };
                if let (Reply::Verified { .. } | Reply::Entries { .. }, false, Ok(Done::Verified(v))) = (&reply, then_to.is_empty(), &o.result) {
                    let take = Action::ExtractOriginals { kit: v.path.clone(), to: then_to };
                    return match (crate::action::apply(self, take), self.tasks.serial_of(Kind::Extract)) {
                        (Applied::Started(Kind::Extract), Some(serial)) => Some(Doing::Extract { answer, serial, verified: Box::new(reply) }),
                        (other, _) => {
                            self.door_answer(answer, other);
                            None
                        }
                    };
                }
                self.door_send(&answer, reply);
                None
            }
            Doing::Extract { answer, serial, verified } => {
                let Some(o) = mine(serial) else { return Some(Doing::Extract { answer, serial, verified }) };
                let reply = extracted_reply(&o.result, *verified);
                self.door_send(&answer, reply);
                None
            }
            Doing::Follow { answer, req, serial: Some(serial), again } => {
                let Some(o) = mine(serial) else { return Some(Doing::Follow { answer, req, serial: Some(serial), again }) };
                if let Err(f) = &o.result {
                    let made = zikaron_glue::doorverbs::HOME.iter().position(|(v, _)| *v == req.verb).and_then(|i| (ROWS[i].make)(self, &req).ok());
                    if made.is_some_and(|a| crate::action::needs_audit(self, &a)) {
                        self.door_send(&answer, refused(f));
                        return None;
                    }
                }
                if o.result.is_ok() && self.catch_up_from_report() {
                    return Some(Doing::Follow { answer, req, serial: None, again });
                }
                if o.result.is_ok() && !again && !self.audit_in_step() {
                    if let (Applied::Started(Kind::Audit), Some(next)) = (crate::action::apply(self, Action::Audit), self.tasks.serial_of(Kind::Audit)) {
                        return Some(Doing::Follow { answer, req, serial: Some(next), again: true });
                    }
                }
                self.door_followed = true;
                self.door_do(Asked { req, answer });
                self.door_followed = false;
                self.door_doing.take()
            }
            Doing::Follow { answer, req, serial: None, again } => {
                if self.catching_up() {
                    return Some(Doing::Follow { answer, req, serial: None, again });
                }
                self.door_followed = true;
                self.door_do(Asked { req, answer });
                self.door_followed = false;
                self.door_doing.take()
            }
            Doing::Estimate { answer, count, serial } => {
                if mine(serial).is_none() {
                    return Some(Doing::Estimate { answer, count, serial });
                }
                match self.said.remove(&Kind::Gas) {
                    Some(Applied::Gas { .. }) => match (crate::action::apply(self, Action::SendBatch { count }), self.tasks.serial_of(Kind::Anchor)) {
                        (Applied::Started(Kind::Anchor), Some(serial)) => return Some(Doing::Send { answer, serial, held: Vec::new() }),
                        (other, _) => self.door_answer(answer, other),
                    },
                    Some(other) => self.door_answer(answer, other),
                    None => self.door_send(&answer, Reply::Closed),
                }
                None
            }
            Doing::Gate { answer, serial, verb, args } => {
                let Some(o) = mine(serial) else { return Some(Doing::Gate { answer, serial, verb, args }) };
                match (&o.result, self.gate_said.take()) {
                    (Err(f), _) => self.door_send(&answer, refused(f)),
                    (Ok(_), Some(Applied::Started(Kind::Gate))) => {
                        if let Some(next) = self.tasks.serial_of(Kind::Gate) {
                            return Some(Doing::Gate { answer, serial: next, verb, args });
                        }
                        let unsure = self.door_unsure();
                        self.door_send(&answer, unsure)
                    }
                    (Ok(_), Some(got)) if verb.is_some() => {
                        let reply = self.local_reply(verb, &args, &got);
                        self.door_told.push(got);
                        self.door_send(&answer, reply);
                    }
                    (Ok(_), Some(got)) => self.door_answer(answer, got),
                    (Ok(_), None) => {
                        let unsure = self.door_unsure();
                        self.door_send(&answer, unsure)
                    }
                }
                None
            }
            Doing::Persona { answer, serial } => {
                let Some(o) = mine(serial) else { return Some(Doing::Persona { answer, serial }) };
                let reply = match &o.result {
                    Ok(_) => face_reply(&self.persona),
                    Err(f) => refused(f),
                };
                self.door_send(&answer, reply);
                None
            }
            Doing::Walk { answer, serial, walked } => {
                if mine(serial).is_none() {
                    return Some(Doing::Walk { answer, serial, walked });
                }
                if self.door_moved() {
                    let unsure = self.door_unsure();
                    self.door_send(&answer, unsure);
                    return None;
                }
                self.door_walk(answer, walked);
                self.door_doing.take()
            }
            Doing::Fresh { answer, serial, then, args } => {
                if mine(serial).is_none() {
                    return Some(Doing::Fresh { answer, serial, then, args });
                }
                self.door_act_asked(answer, *then, args);
                self.door_doing.take()
            }
            Doing::Landing { answer, serial, kind, verb, args } => {
                let Some(o) = mine(serial) else { return Some(Doing::Landing { answer, serial, kind, verb, args }) };
                let back = if crate::cli_local::back_said(kind) {
                    Some(self.said.remove(&kind))
                } else if crate::cli_local::back_vault(kind) {
                    Some(self.vault_said.take())
                } else {
                    None
                };
                let reply = match back {
                    Some(Some(Applied::Started(k))) => match self.tasks.serial_of(k) {
                        Some(next) if k != kind || next != serial => return Some(Doing::Landing { answer, serial: next, kind: k, verb, args }),
                        _ => unexpected(kind),
                    },
                    Some(Some(got)) => self.local_reply(verb, &args, &got),
                    Some(None) => unexpected(kind),
                    None => crate::cli_local::landed_here(self, &o.result).unwrap_or_else(|| unexpected(kind)),
                };
                self.door_send(&answer, reply);
                None
            }
            Doing::Joined { answer, serial } => {
                let Some(o) = mine(serial) else { return Some(Doing::Joined { answer, serial }) };
                let reply = match &o.result {
                    Ok(Done::FaceJoined(j)) => joined_reply(j),
                    Ok(_) => unexpected(Kind::FaceJoined),
                    Err(f) => refused(f),
                };
                self.door_send(&answer, reply);
                None
            }
            Doing::Clean { answer, serial } => {
                let Some(o) = mine(serial) else { return Some(Doing::Clean { answer, serial }) };
                let reply = match &o.result {
                    Ok(Done::Cleaned { plan, done }) => cleaned_reply(plan, *done),
                    Ok(_) => unexpected(Kind::Clean),
                    Err(f) => refused(f),
                };
                self.door_send(&answer, reply);
                None
            }
            Doing::Send { answer, serial, mut held } => {
                let Some(o) = mine(serial) else { return Some(Doing::Send { answer, serial, held }) };
                match &o.result {
                    Ok(Done::Submitted { held: gone, .. }) => held.extend(gone.iter().cloned()),
                    Err(f) => held.extend(f.gone().iter().cloned()),
                    _ => {}
                }
                if let (Ok(Done::Submitted { .. }), Some(next)) = (&o.result, self.tasks.serial_of(Kind::Anchor)) {
                    if next != serial {
                        return Some(Doing::Send { answer, serial: next, held });
                    }
                }
                let reply = sent_reply(&o.result).unwrap_or_else(|| unexpected(Kind::Anchor));
                let reply = self.with_left(reply, held, o.result.as_ref().err());
                self.door_send(&answer, reply);
                None
            }
            Doing::Bump { answer, serial, then } => {
                let Some(o) = mine(serial) else { return Some(Doing::Bump { answer, serial, then }) };
                if let (Ok(Done::Submitted { .. }), Some(next)) = (&o.result, self.tasks.serial_of(Kind::Anchor)) {
                    if next != serial {
                        return Some(Doing::Bump { answer, serial: next, then });
                    }
                }
                if !crate::cli_local::offered(&o.result) {
                    let reply = sent_reply(&o.result).unwrap_or_else(|| unexpected(Kind::Anchor));
                    self.door_send(&answer, reply);
                    return None;
                }
                self.door_act(answer, *then);
                self.door_doing.take()
            }
        }
    }
}

impl Shell {
    fn with_left(&self, reply: Reply, held: Vec<String>, failed: Option<&Fault>) -> Reply {
        use crate::queue::Kept as _;
        let queue = self.home.as_ref().filter(|_| failed.is_some()).and_then(|h| crate::queue::Queue::read(h).ok()).unwrap_or_default();
        let (held, owed) = zikaron_cli::sealedsend::left_and_owed(held, failed.map(|f| (f.on_chain().map(|_| f.held_by_all()), &queue)));
        match held.is_empty() && owed.is_empty() {
            true => reply,
            false => Reply::Beside { reply: Box::new(reply), held, owed },
        }
    }
}

pub fn sent_reply(result: &Result<Done, Fault>) -> Option<Reply> {
    Some(match result {
        Ok(Done::Submitted { tx, .. }) => Reply::NotYet { tx: tx.clone(), waited: 0 },
        Ok(Done::Anchored { unbumped: Some(f), .. }) => refused(f),
        Ok(Done::Anchored { tx, state, voided, waited, .. }) => match crate::action::receipt_of(state) {
            _ if *voided => Reply::Voided { tx: tx.clone() },
            Some((1, block)) => Reply::Anchored { tx: tx.clone(), block },
            Some((status, _)) => Reply::Reverted { tx: tx.clone(), status },
            None if crate::action::receipt_unheard(state) => Reply::Unheard { tx: tx.clone(), detail: state.clone() },
            None => Reply::NotYet { tx: tx.clone(), waited: *waited },
        },
        Ok(_) => return None,
        Err(f) => refused(f),
    })
}

pub fn kit_reply(result: &Result<Done, Fault>) -> Option<Reply> {
    Some(match result {
        Ok(Done::Kit { path, kit_id, entries, files, dropped, originals, left_out, unreadable, withdrawn, bare, companion, .. }) => Reply::Kit {
            kit_id: kit_id.clone(),
            path: path.clone(),
            entries: *entries as u64,
            files: *files as u64,
            dropped: dropped.clone(),
            originals: originals.clone(),
            left_out: left_out.iter().cloned().chain(unreadable.iter().map(|(p, _)| p.clone())).chain(withdrawn.iter().cloned()).chain(bare.iter().map(|b| b.work.clone())).collect(),
            companion: companion.clone(),
        },
        Ok(_) => return None,
        Err(f) => refused(f),
    })
}

pub fn extracted_reply(result: &Result<Done, Fault>, verified: Reply) -> Reply {
    match (result, verified) {
        (Ok(Done::Extracted { landed, .. }), Reply::Verified { kit_id, entries, records, unanswered, work, .. }) => Reply::Verified {
            kit_id,
            entries,
            records,
            taken: Some(zikaron_glue::door::Taken { path: landed.to.display().to_string(), names: landed.names.clone() }),
            unanswered,
            work,
        },
        (Ok(_), _) => refused(&Fault::known(Known::OutcomeLost, Kind::Extract.as_str().to_string())),
        (Err(f), _) => refused(f),
    }
}

pub fn verified_reply(v: &crate::verifyx::Verified) -> Reply {
    if let (true, Some(crate::verifyx::FileSeen::Unread(f))) = (v.kit.as_ref().is_none_or(|k| k.ok), v.file.as_ref().map(|f| &f.seen)) {
        return refused(f);
    }
    let read = |kit_id: String, entries: usize| Reply::Verified {
        kit_id,
        entries: entries as u64,
        records: v.records.iter().map(|r| zikaron_glue::door::Record { entry_id: r.id.clone(), content: r.content.clone(), original: r.original, chain: r.chain, deleted: r.deleted.as_ref().map(|d| d.by.clone()) }).collect(),
        taken: None,
        unanswered: v.unanswered.clone(),
        work: (!v.work.trim().is_empty() || v.file.is_some()).then(|| zikaron_glue::door::WorkSeen {
            found: (!v.work.trim().is_empty()).then(|| v.work_found.unwrap_or(false)),
            file: v.file.as_ref().and_then(|f| match &f.seen {
                crate::verifyx::FileSeen::Read { digest, entry } => Some(zikaron_glue::door::FileSeen { found: entry.is_some(), digest: digest.clone(), entry: entry.clone() }),
                _ => None,
            }),
            mismatches: v.mismatches.clone(),
        }),
    };
    match &v.kit {
        Some(k) if k.ok => read(k.kit_id.clone(), k.entries),
        Some(k) => Reply::KitRefused { verdict: k.verdict.clone(), subject: Some(k.subject.clone()).filter(|x| !x.is_empty()) },
        None => match read(String::new(), v.entries) {
            Reply::Verified { entries, unanswered, work, .. } => Reply::Entries {
                entries,
                rejected: v.rejected.iter().map(|r| zikaron_glue::door::RejectedFile { file: r.file.clone(), why: r.why.clone() }).collect(),
                records: v.on_chain.iter().map(|(id, chain)| zikaron_glue::door::EntryOn { entry_id: id.clone(), chain: *chain }).collect(),
                unanswered,
                work,
            },
            other => other,
        },
    }
}

pub fn cleaned_reply(plan: &zikaron_seal::exports::Plan, done: bool) -> Reply {
    let row = |i: &zikaron_seal::exports::Item, why: Option<&zikaron_seal::exports::Why>| zikaron_glue::door::Cleared { kind: i.kind.word().to_string(), path: i.path.clone(), link: i.link.clone(), why: why.map(|w| w.word().to_string()) };
    Reply::Cleaned { done, removed: plan.remove.iter().map(|i| row(i, None)).collect(), kept: plan.keep.iter().map(|(i, w)| row(i, Some(w))).collect() }
}

impl Doing {
    fn answer(&self) -> &Sender<Reply> {
        match self {
            Doing::Record { answer, .. }
            | Doing::Kit { answer, .. }
            | Doing::Verify { answer, .. }
            | Doing::Extract { answer, .. }
            | Doing::Estimate { answer, .. }
            | Doing::Follow { answer, .. }
            | Doing::Gate { answer, .. }
            | Doing::Walk { answer, .. }
            | Doing::Clean { answer, .. }
            | Doing::Persona { answer, .. }
            | Doing::Joined { answer, .. }
            | Doing::Fresh { answer, .. }
            | Doing::Landing { answer, .. }
            | Doing::Bump { answer, .. }
            | Doing::Send { answer, .. } => answer,
        }
    }
}

#[cfg(test)]
mod own_reasons {
    use super::*;
    use crate::fault::Owned;
    use zikaron_glue::door::Own;

    #[test]
    fn every_desktop_code_has_one_row_in_the_door_table() {
        let mut want: Vec<&str> = Known::ALL.iter().map(|k| k.as_str()).collect();
        let mut got: Vec<&str> = zikaron_glue::door::DESK.iter().map(|(c, _, _)| *c).collect();
        want.sort_unstable();
        got.sort_unstable();
        let n = got.len();
        got.dedup();
        assert_eq!(n, got.len(), "a code twice in the table");
        assert_eq!(got, want, "the table is the desktop's closed table of codes");
        for k in Known::ALL {
            match refused(&Fault::known(k, "t")) {
                Reply::Refused { code, .. } => assert!(zikaron_glue::door::desk_reason(&code).is_some(), "{k:?}"),
                _ => {}
            }
        }
    }

    #[test]
    fn what_refused_goes_through_the_door_by_the_command_lines_own_reason() {
        let own = |f: &Fault| match refused(f) {
            Reply::Refused { own, .. } => own,
            other => panic!("a refusal: {other:?}"),
        };
        let issue = Fault::known(Known::BookCode, "11155111").owned(Owned::Reason(Own::IssueRefused));
        assert!(matches!(refused(&issue), Reply::Refused { ref code, network: false, own: Some(Own::IssueRefused), .. } if code == "BOOK_CODE"));
        let unreached = Fault::known(Known::Unreachable, "node").owned(Owned::Reason(Own::SendRefused));
        assert!(matches!(refused(&unreached), Reply::Refused { network: true, own: Some(Own::SendRefused), .. }));
        for (k, o) in [(Known::LedgerNotFetched, Some(Own::ReadOnly)), (Known::NewerElsewhere, Some(Own::ReadOnly)), (Known::Broken, Some(Own::ReadOnly)), (Known::HandedOff, Some(Own::HandedOff)), (Known::Unreachable, Some(Own::ChainUnread)), (Known::Disagree, Some(Own::ChainUnread)), (Known::NoChainId, Some(Own::ChainUnread)), (Known::NoRegistry, Some(Own::ChainUnread)), (Known::ReadOnly, None)] {
            assert_eq!(own(&Fault::known(k, "t").gate_owned()), o, "{k:?}");
        }
        match refused(&Fault::from(crate::chainx::disagree_trouble("2 differ")).gate_owned()) {
            Reply::Refused { code, tail, own: Some(Own::ChainUnread), .. } => assert_eq!((code.as_str(), tail.as_str()), ("DISAGREE", "2 differ")),
            other => panic!("the chain not read: {other:?}"),
        }
        assert_eq!(own(&Fault::known(Known::HandedOver, "0x1")), None, "another cause: the desktop's own");
        assert_eq!(Known::NotMoved.as_str(), zikaron_glue::door::TIP_NOT_MOVED);
        let late = Fault::known(Known::NotIncluded, "0xt").owned(Owned::NotIncluded { entry: "0xe".into(), ledger: "/l".into() });
        assert_eq!(refused(&late), Reply::Noticed { entry_id: "0xe".into(), ledger: "/l".into(), tx: "0xt".into(), notice: crate::sendx::NOT_INCLUDED.into(), withdrawn: false });
    }
}
