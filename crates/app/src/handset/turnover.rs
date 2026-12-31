use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError};

use zikaron::json::Value;
use zikaron_cli::handoff::{self, Zk};
use zikaron_seal::handover::{self, HandId, Note, Pen, Refusal};

use super::Hand;
use crate::action::{Action, Applied};
use crate::fault::{Fault, Known};
use crate::lang::{fill1, t, Key};
use crate::shell::Shell;
use crate::shown::said::{Line, Voice};
use crate::shown::{b, len, obj, s, text};
use crate::task::Kind;

pub const EXT: &str = "zkhand";

type FileRead = Result<(Vec<Vec<u8>>, Note), handoff::Unread>;

#[derive(Default)]
pub(super) struct Turnover {
    out: Option<Out>,
    taking: Option<(String, Receiver<FileRead>)>,
}

struct Out {
    path: String,
    key: [u8; 32],
    before: Pen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stored {
    Whole,
    Untouched,
    Unsure,
}

impl Stored {
    pub fn of(word: &str) -> Option<Stored> {
        match word {
            "whole" => Some(Stored::Whole),
            "untouched" => Some(Stored::Untouched),
            "unsure" => Some(Stored::Unsure),
            _ => None,
        }
    }
}

pub(super) struct No {
    said: &'static str,
    next: &'static str,
    raw: String,
}

fn no(said: Key, next: Key, raw: impl Into<String>) -> No {
    No { said: t(said), next: t(next), raw: raw.into() }
}

fn items_of(sh: &Shell) -> Result<Vec<Vec<u8>>, Fault> {
    let home = sh.home.as_ref().ok_or_else(|| Fault::known(Known::NoHome, String::new()))?;
    Ok(home.ledger()?.pile()?.items)
}

pub fn on_its_way(sh: &Shell) -> bool {
    sh.tasks.in_flight(Kind::Anchor) || sh.tasks.in_flight(Kind::Gate) || !sh.queue.submitted().is_empty() || sh.queue.items.iter().any(|q| q.step.in_flight())
}

pub fn may_hand(sh: &Shell) -> Result<(), Fault> {
    if sh.handed_off.is_none() {
        sh.may_write_entries()?;
    } else if !sh.writable() {
        return Err(Fault::known(Known::ReadOnly, String::new()));
    }
    if !sh.rooted {
        return Err(Fault::known(Known::NoGenesis, String::new()));
    }
    if on_its_way(sh) {
        return Err(Fault::known(Known::InFlight, Kind::Anchor.as_str().to_string()).worded(Some(Key::HandWaitsForBatch), Some(Key::FaultNextInFlight)));
    }
    Ok(())
}

pub fn out(sh: &Shell) -> Value {
    let away = sh.handed_off.is_some();
    let may = may_hand(sh);
    obj(vec![
        ("away", b(away)),
        ("can", b(may.is_ok())),
        ("why", text(may.err().map(|f| f.human().to_string()))),
        ("entries", len(sh.rows.as_ref().map_or(0, |(r, _)| r.len()))),
        ("queued", len(sh.queue.len())),
        ("takes", b(sh.home.is_some() && sh.anchor.is_some() && !sh.handed.is_some() && sh.audit.as_ref().is_none_or(|a| !a.broken))),
    ])
}

fn pens() -> Result<(std::path::PathBuf, handover::Pens), Fault> {
    let machine = crate::home::machine_dir()?;
    let pens = zikaron_seal::pens::read(&machine)?;
    Ok((machine, pens))
}

impl Hand {
    pub fn hand_out(&mut self) -> Result<String, Fault> {
        may_hand(&self.shell)?;
        let items = items_of(&self.shell)?;
        let root = handoff::root_id(&items).ok_or_else(|| Fault::known(Known::ForkedRoot, String::new()))?;
        if !handover::Form::one_line(&Zk, &items) {
            return Err(Fault::known(Known::Broken, String::new()));
        }
        let day = crate::when::day((self.shell.clock)());
        let who = self.shell.seat_root().unwrap_or_default();
        let room = self.rooms.room("out").map_err(Fault::unknown)?;
        let path = Path::new(&room).join(format!("ledger-{}-{day}.{EXT}", who.trim_start_matches("0x").chars().take(6).collect::<String>()));
        let (machine, mut pens) = pens()?;
        let key = zikaron_seal::pens::key_of(&machine, &root)?;
        let before = pens.pen(&key);
        let fresh = zikaron_seal::trouble::random(16).ok().and_then(|x| <[u8; 16]>::try_from(x).ok()).ok_or_else(|| Fault::known(Known::Entropy, String::new()))?;
        let (note, after) = handover::give(&before, HandId(fresh));
        pens.set(&key, after);
        zikaron_seal::pens::write(&machine, &pens)?;
        self.shell.reread_pens();
        if let Err(e) = handoff::write_file(&path, &items, &note) {
            pens.set(&key, before);
            zikaron_seal::pens::write(&machine, &pens)?;
            self.shell.reread_pens();
            let _ = self.rooms.done(&room);
            return Err(Fault::of_landing(e));
        }
        let path = path.display().to_string();
        self.turnover.out = Some(Out { path: path.clone(), key, before });
        Ok(path)
    }

    pub fn hand_stored(&mut self, how: Stored) -> Result<(), String> {
        let out = self.turnover.out.take().ok_or("no handoff file is waiting to be stored")?;
        let _ = self.rooms.done(&out.path);
        if how == Stored::Untouched {
            let said = |f: Fault| format!("{} \u{b7} {}", f.said(), f.tail());
            let (machine, mut pens) = pens().map_err(said)?;
            pens.set(&out.key, out.before);
            zikaron_seal::pens::write(&machine, &pens).map_err(|t| said(t.into()))?;
            self.shell.reread_pens();
            return Ok(());
        }
        let first = matches!(out.before, Pen::Holds { .. });
        let line = match (how, first) {
            (Stored::Whole, true) => Key::HandedAway,
            (Stored::Whole, false) => Key::HandSavedAgain,
            _ => Key::HandUnsure,
        };
        self.say(None, [Line::plain(t(line), if how == Stored::Whole { Voice::Note } else { Voice::Bad })]);
        Ok(())
    }

    pub fn hand_take(&mut self, path: &str) -> Result<(), String> {
        if !self.rooms.brings_in(path) {
            return Err(format!("{} \u{b7} path", super::act::E_NOT_HANDED_IN));
        }
        if self.turnover.taking.is_some() {
            return Err("a handoff file is already being read".to_string());
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let (at, wake) = (path.to_string(), self.wake.clone());
        crate::task::start_named("take-handoff", move || {
            let _ = tx.send(handoff::read_file(Path::new(&at)));
            wake();
        })
        .map_err(|e| e.to_string())?;
        self.turnover.taking = Some((path.to_string(), rx));
        Ok(())
    }

    pub(super) fn taking(&self) -> bool {
        self.turnover.taking.is_some()
    }

    pub(super) fn taking_turn(&mut self) -> Option<Value> {
        let read = match self.turnover.taking.as_ref()?.1.try_recv() {
            Ok(read) => read,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(handoff::Unread { token: "E_READ".to_string(), detail: None }),
        };
        let path = self.turnover.taking.take().map(|(path, _)| path).unwrap_or_default();
        let got = match read {
            Ok((theirs, note)) => self.take_in(theirs, &note),
            Err(u) => Err(no(Key::HandUnreadable, Key::HandUnreadableNext, [Some(u.token), u.detail].into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} "))),
        };
        let _ = self.rooms.done(&path);
        Some(match got {
            Ok((written, entries)) => {
                let free = self.shell.may_write_entries().is_ok();
                self.say(None, [Line::plain(if free { fill1(Key::HandTaken, &written.to_string()) } else { t(Key::HandTakenChecking).to_string() }, Voice::Note)]);
                obj(vec![("kind", s("hand")), ("ok", b(true)), ("written", len(written)), ("entries", len(entries)), ("checking", b(!free))])
            }
            Err(x) => obj(vec![("kind", s("hand")), ("ok", b(false)), ("fault", obj(vec![("human", s(x.said)), ("next", s(x.next)), ("detail", s(x.raw))]))]),
        })
    }

    fn take_in(&mut self, theirs: Vec<Vec<u8>>, note: &Note) -> Result<(usize, usize), No> {
        let theirs = handoff::by_seq(theirs);
        let plain = |f: Fault| no(Key::HandNotTaken, Key::HandUnreadableNext, f.evidence());
        let torn = || no(Key::HandUnreadable, Key::HandUnreadableNext, "NOT_ONE_LINE");
        let root = handoff::root_id(&theirs).ok_or_else(torn)?;
        let author = crate::auditx::root_of(&theirs).map_err(|_| torn())?;
        if !self.shell.seat_root().is_some_and(|a| a.eq_ignore_ascii_case(&author)) {
            return Err(no(Key::HandOtherLedger, Key::HandOtherLedgerNext, author));
        }
        if self.shell.handed_off.is_none() && !self.shell.writable() {
            return Err(no(Key::HandNotTaken, Key::HandUnreadableNext, "READ_ONLY"));
        }
        let mine = items_of(&self.shell).map_err(plain)?;
        let (machine, mut pens) = pens().map_err(plain)?;
        let key = zikaron_seal::pens::key_of(&machine, &root).map_err(|t| plain(t.into()))?;
        let (new, pen) = handover::take(&Zk, &pens.pen(&key), &mine, note, &theirs).map_err(|why| match why {
            Refusal::NotBack { handed } => no(Key::HandNotBack, Key::HandNotBackNext, handed.hex()),
            Refusal::Ahead(id) => no(Key::HandAhead, Key::HandAheadNext, zikaron::hexfmt::encode(&id)),
            Refusal::NotOneLine | Refusal::Handed(_) => torn(),
        })?;
        let home = self.shell.home.as_ref().ok_or_else(torn)?;
        let ledger = home.ledger().map_err(|t| plain(t.into()))?;
        if !new.is_empty() {
            crate::restorex::came_from_elsewhere(home).map_err(plain)?;
        }
        for item in &new {
            let id = zikaron::hexfmt::encode(&zikaron_glue::book::entry_id(item));
            let name = zikaron_store::layout::EntryName::parse(id.trim_start_matches("0x")).ok_or_else(torn)?;
            ledger.append(&name, item).map_err(|t| plain(t.into()))?;
        }
        let written = new.len();
        pens.set(&key, pen);
        zikaron_seal::pens::write(&machine, &pens).map_err(|t| plain(t.into()))?;
        self.shell.reread_pens();
        self.settle_taken(&theirs);
        Ok((written, theirs.len()))
    }

    fn settle_taken(&mut self, theirs: &[Vec<u8>]) {
        let laid = self.rooms.room("pick").and_then(|room| {
            for item in theirs {
                let id = zikaron::hexfmt::encode(&zikaron_glue::book::entry_id(item));
                let Some(name) = zikaron_store::layout::EntryName::parse(id.trim_start_matches("0x")) else { continue };
                std::fs::write(Path::new(&room).join(zikaron_store::layout::entry_file_name(&name)), item).map_err(|e| e.to_string())?;
            }
            Ok(room)
        });
        let Ok(room) = laid else { return };
        if let Applied::Trouble(f) = crate::action::apply(&mut self.shell, Action::Adopt { dir: room.clone() }) {
            self.shell.faults.push(f);
        }
        let _ = self.rooms.done(&room);
    }
}
