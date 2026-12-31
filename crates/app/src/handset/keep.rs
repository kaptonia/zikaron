use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use zikaron::json::Value;

use super::{Hand, Wake};
use crate::anchorx::For;
use crate::fault::{Fault, Known};
use crate::lang::{fill1, fill3, t, Key};
use crate::originals::{self, Row, Unkept};
use crate::shell::Shell;
use crate::shown::{self, b, len, list, n, obj, opt, s, text, width};
use crate::task::Kind;

const RING_FROM: u64 = 20 * 1024 * 1024;

pub const FROM: [&str; 4] = ["shot", "album", "file", "share"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bad {
    Full(String),
    Gone(String),
    Denied(String),
    Empty(String),
    Odd(String),
    Other(Fault),
}

impl Bad {
    pub fn of(kind: &str, raw: String) -> Option<Bad> {
        Some(match kind {
            "space" => Bad::Full(raw),
            "gone" => Bad::Gone(raw),
            "perm" => Bad::Denied(raw),
            "empty" => Bad::Empty(raw),
            "odd" => Bad::Odd(raw),
            _ => return None,
        })
    }

    fn from(u: Unkept) -> Bad {
        match u {
            Unkept::Full(raw) => Bad::Full(raw),
            Unkept::Other(f) => match f.which() {
                Some(Known::FileMissing) => Bad::Gone(f.shown()),
                Some(Known::Denied) => Bad::Denied(f.shown()),
                Some(Known::DirEmpty) => Bad::Empty(f.shown()),
                _ => Bad::Other(f),
            },
        }
    }

    fn kind(&self) -> &'static str {
        match self {
            Bad::Full(_) => "space",
            Bad::Gone(_) => "gone",
            Bad::Denied(_) => "perm",
            Bad::Empty(_) => "empty",
            Bad::Odd(_) => "odd",
            Bad::Other(_) => "other",
        }
    }

    fn said(&self) -> (String, String, String) {
        let word = |what: Key, next: Key, raw: &String| (t(what).to_string(), t(next).to_string(), raw.clone());
        match self {
            Bad::Full(raw) => word(Key::KeepFull, Key::KeepFullNext, raw),
            Bad::Gone(raw) => word(Key::FaultWhatFileMissing, Key::PickAgain, raw),
            Bad::Denied(raw) => word(Key::FaultWhatDenied, Key::FaultNextDenied, raw),
            Bad::Empty(raw) => word(Key::FaultWhatDirEmpty, Key::PickOtherFolder, raw),
            Bad::Odd(raw) => word(Key::KeepOdd, Key::KeepOddNext, raw),
            Bad::Other(f) => (f.human().to_string(), f.next(), f.shown()),
        }
    }
}

#[derive(Clone, Debug)]
enum State {
    Coming(u64),
    Waiting,
    Sealing(Arc<AtomicU64>),
    Sealed(Row),
    Ready(Row),
    Bad(Bad),
}

#[derive(Clone, Debug)]
struct Item {
    id: u64,
    name: String,
    from: &'static str,
    dir: bool,
    size: u64,
    source: Option<String>,
    state: State,
}

impl Item {
    fn row(&self) -> Option<&Row> {
        match &self.state {
            State::Sealed(r) | State::Ready(r) => Some(r),
            _ => None,
        }
    }

    fn part(&self) -> Option<u64> {
        let half = u64::from(self.from != "shot");
        match &self.state {
            _ if self.size < RING_FROM || self.dir => None,
            State::Coming(p) => Some(p / (1 + half)),
            State::Waiting => Some(500 * half),
            State::Sealing(p) => Some(500 * half + p.load(Ordering::Relaxed) / (1 + half)),
            _ => None,
        }
    }

    fn moving(&self) -> bool {
        matches!(self.state, State::Sealing(_) | State::Sealed(_) | State::Waiting | State::Coming(_))
    }
}

struct Job {
    id: u64,
    ready: Arc<originals::Ready>,
    source: PathBuf,
    name: String,
    dir: bool,
    part: Arc<AtomicU64>,
}

type Landed = (u64, Result<Row, Unkept>);

struct Worker {
    jobs: Sender<Job>,
    landed: Receiver<Landed>,
}

struct Written {
    id: String,
    name: String,
    content: String,
    dir: bool,
}

#[derive(Default)]
pub struct Keep {
    last: u64,
    items: Vec<Item>,
    worker: Option<Worker>,
    dropped: Vec<(u64, String)>,
    writing: Vec<u64>,
    written: Vec<Written>,
    stop: Option<(usize, usize, String, Fault)>,
    moved: u64,
    settle: bool,
}

pub fn odd_folder(path: &str) -> Option<String> {
    std::path::Path::new(path).join(".git").exists().then(|| format!("{}/.git", width::file_name(path)))
}

fn clean_name(name: &str) -> String {
    let c: String = name.chars().map(|c| if c == '/' || c == '\0' { '_' } else { c }).collect();
    if c.trim().is_empty() || c == "." || c == ".." { "file".to_string() } else { c }
}

fn begin(wake: Wake) -> Result<Worker, String> {
    let (jobs, inbox) = channel::<Job>();
    let (out, landed) = channel::<Landed>();
    crate::task::start_named("keep-originals", move || {
        while let Ok(j) = inbox.recv() {
            let tick = |done: u64, total: u64| j.part.store(done.saturating_mul(1000).checked_div(total).unwrap_or(1000), Ordering::Relaxed);
            let got = if j.dir { originals::fold_in(&j.source, &j.name) } else { originals::seal_in(&j.ready, &j.source, &j.name, &tick) };
            if out.send((j.id, got)).is_err() {
                return;
            }
            wake();
        }
    })
    .map_err(|e| e.to_string())?;
    Ok(Worker { jobs, landed })
}

pub fn may_write_index(sh: &Shell) -> bool {
    sh.unlocked() && !sh.rekeying && !sh.swapping && !sh.tasks.in_flight(Kind::Vault)
}

impl Keep {
    fn at(&mut self, id: u64) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    pub(super) fn stamp(&self) -> (u64, u64) {
        (self.moved, self.items.iter().filter_map(Item::part).sum())
    }

    pub(super) fn busy(&self) -> bool {
        self.items.iter().any(|i| matches!(i.state, State::Sealing(_)))
    }

    pub(super) fn live(&self) -> Vec<String> {
        self.items.iter().filter_map(Item::row).map(originals::path_of).collect()
    }

    pub(super) fn settle_next(&mut self) {
        self.settle = true;
    }

    pub(super) fn takes(&self, path: &str) -> bool {
        self.items.iter().any(|i| matches!(&i.state, State::Ready(r) if originals::path_of(r) == path))
    }

    pub(super) fn writes(&mut self, files: &[String]) {
        self.stop = None;
        self.writing = files.iter().filter_map(|p| self.items.iter().find(|i| i.row().is_some_and(|r| originals::path_of(r) == *p)).map(|i| i.id)).collect();
    }

    pub(super) fn recorded(&mut self, ids: &[String], stopped: Option<&(usize, String, Fault)>) -> Vec<String> {
        let mut folders = Vec::new();
        let writing = std::mem::take(&mut self.writing);
        for (id, entry) in writing.iter().zip(ids) {
            if let Some(i) = self.items.iter().position(|i| i.id == *id) {
                let item = self.items.remove(i);
                folders.extend(item.source.clone().filter(|_| item.dir));
                if let Some(r) = item.row() {
                    self.written.push(Written { id: entry.clone(), name: r.name.clone(), content: r.content.clone(), dir: r.dir });
                }
            }
        }
        if let Some((i, _, f)) = stopped {
            if let Some(item) = writing.get(*i).and_then(|id| self.at(*id)) {
                let name = item.name.clone();
                self.stop = Some((self.written.len(), self.written.len() + 1, name, f.clone()));
            }
        }
        self.moved += 1;
        folders
    }
}

impl Hand {
    pub fn keep_open(&mut self, name: &str, from: &str, dir: bool, size: u64) -> Result<u64, String> {
        let from = FROM.into_iter().find(|f| *f == from).ok_or_else(|| format!("from is shot, album, file or share, not {from}"))?;
        let k = &mut self.keep;
        k.last += 1;
        k.moved += 1;
        k.items.push(Item { id: k.last, name: clean_name(name), from, dir, size, source: None, state: State::Coming(0) });
        Ok(k.last)
    }

    pub fn keep_part(&mut self, id: u64, permille: u64) {
        if let Some(Item { state: State::Coming(p), .. }) = self.keep.at(id) {
            *p = permille.min(1000);
        }
    }

    pub fn keep(&mut self, id: u64, path: &str) -> Result<(), String> {
        if !self.rooms.brings_in(path) {
            return Err(format!("{} \u{b7} {path}", super::files::E_NOT_A_ROOM));
        }
        let Some(item) = self.keep.at(id) else {
            return self.rooms.done(path);
        };
        item.source = Some(path.to_string());
        item.size = std::fs::metadata(path).map(|m| if m.is_file() { m.len() } else { 0 }).unwrap_or(item.size);
        item.state = match odd_folder(path).filter(|_| item.dir) {
            Some(raw) => State::Bad(Bad::Odd(raw)),
            None => State::Waiting,
        };
        self.keep.moved += 1;
        Ok(())
    }

    pub fn keep_fail(&mut self, id: u64, kind: &str, raw: &str) -> Result<(), String> {
        let bad = Bad::of(kind, raw.to_string()).ok_or_else(|| format!("kind is space, gone, perm, empty or odd, not {kind}"))?;
        if let Some(item) = self.keep.at(id) {
            item.state = State::Bad(bad);
        }
        self.keep.moved += 1;
        Ok(())
    }

    pub fn keep_again(&mut self, id: u64) -> bool {
        let Some(item) = self.keep.at(id) else { return false };
        let here = item.source.as_ref().is_some_and(|p| std::path::Path::new(p).exists());
        item.state = if here { State::Waiting } else { State::Coming(0) };
        self.keep.moved += 1;
        here
    }

    pub fn keep_drop(&mut self, ids: &[u64]) -> Result<(), String> {
        if self.shell.tasks.in_flight(Kind::Record) {
            return Err("the files are being recorded".to_string());
        }
        let (gone, kept): (Vec<Item>, Vec<Item>) = std::mem::take(&mut self.keep.items).into_iter().partition(|i| ids.contains(&i.id));
        self.keep.items = kept;
        self.keep.stop = None;
        self.keep.moved += 1;
        for item in gone {
            if let State::Ready(r) = &item.state {
                if let Err(f) = originals::drop_draft(&originals::path_of(r)) {
                    self.shell.faults.push(f);
                }
            } else if let State::Sealed(r) = &item.state {
                originals::discard_row(r);
            }
            match (item.source, &item.state) {
                (Some(at), State::Sealing(_)) => self.keep.dropped.push((item.id, at)),
                (at, _) => self.let_go(at.as_deref()),
            }
        }
        Ok(())
    }

    pub fn keep_end(&mut self) -> Result<(), String> {
        let all: Vec<u64> = self.keep.items.iter().map(|i| i.id).collect();
        self.keep_drop(&all)?;
        self.keep.written.clear();
        Ok(())
    }

    fn let_go(&mut self, source: Option<&str>) {
        if let Some(p) = source {
            let _ = self.rooms.done(p);
        }
    }

    pub(super) fn keep_turn(&mut self) {
        let landed: Vec<Landed> = self.keep.worker.iter().flat_map(|w| w.landed.try_iter()).collect();
        for (id, got) in landed {
            self.keep.moved += 1;
            match (self.keep.at(id), got) {
                (Some(item), Ok(row)) => item.state = State::Sealed(row),
                (Some(item), Err(u)) => item.state = State::Bad(Bad::from(u)),
                (None, got) => {
                    if let Ok(row) = &got {
                        originals::discard_row(row);
                    }
                    if let Some(i) = self.keep.dropped.iter().position(|(x, _)| *x == id) {
                        let (_, at) = self.keep.dropped.remove(i);
                        self.let_go(Some(&at));
                    }
                }
            }
        }
        if !self.shell.tasks.in_flight(Kind::Record) && !self.shell.said.contains_key(&Kind::Record) {
            self.keep.writing.clear();
        }
        if !may_write_index(&self.shell) {
            return;
        }
        if std::mem::take(&mut self.keep.settle) {
            if let Err(f) = originals::settle(&self.keep.live()) {
                self.shell.faults.push(f);
            }
        }
        for i in 0..self.keep.items.len() {
            let State::Sealed(row) = self.keep.items[i].state.clone() else { continue };
            self.keep.moved += 1;
            let source = self.keep.items[i].source.clone();
            match originals::add(row.clone()) {
                Ok(()) => {
                    self.keep.items[i].state = State::Ready(row.clone());
                    if !row.dir {
                        self.let_go(source.as_deref());
                    }
                }
                Err(f) => {
                    originals::discard_row(&row);
                    self.keep.items[i].state = State::Bad(Bad::Other(f));
                }
            }
        }
        if self.keep.items.iter().any(|i| matches!(i.state, State::Waiting)) {
            self.start_sealing();
        }
    }

    fn start_sealing(&mut self) {
        let ready = match originals::ready() {
            Ok(r) => Arc::new(r),
            Err(f) => return self.none_sealed(&Bad::Other(f)),
        };
        if self.keep.worker.is_none() {
            match begin(self.wake.clone()) {
                Ok(w) => self.keep.worker = Some(w),
                Err(e) => return self.none_sealed(&Bad::Other(Fault::known(Known::Landing, e))),
            }
        }
        let k = &mut self.keep;
        k.moved += 1;
        let Some(w) = k.worker.as_ref() else { return };
        for item in k.items.iter_mut().filter(|i| matches!(i.state, State::Waiting)) {
            let Some(source) = item.source.as_ref() else { continue };
            let part = Arc::new(AtomicU64::new(0));
            let job = Job { id: item.id, ready: ready.clone(), source: PathBuf::from(source), name: item.name.clone(), dir: item.dir, part: part.clone() };
            item.state = match w.jobs.send(job) {
                Ok(()) => State::Sealing(part),
                Err(e) => State::Bad(Bad::Other(Fault::known(Known::Landing, e.to_string()))),
            };
        }
    }

    fn none_sealed(&mut self, bad: &Bad) {
        self.keep.moved += 1;
        for item in self.keep.items.iter_mut().filter(|i| matches!(i.state, State::Waiting)) {
            item.state = State::Bad(bad.clone());
        }
    }

    pub fn opener(&self, content: &str) -> Result<originals::Opener, String> {
        if !self.shell.unlocked() {
            return Err(Fault::known(Known::Locked, String::new()).human().to_string());
        }
        originals::opener(content).map_err(|f| f.human().to_string())
    }

    pub fn out_place(&self, dir: &str, name: &str) -> Result<PathBuf, String> {
        if !self.rooms.goes_out(dir) {
            return Err(format!("{} \u{b7} {dir}", super::files::E_NOT_A_ROOM));
        }
        Ok(std::path::Path::new(dir).join(clean_name(name)))
    }
}

pub struct View<'a> {
    pub made_for: [&'a str; 4],
    pub asked: bool,
}

const FIELDS: [&str; 4] = ["app", "identity", "ref", "seat"];

pub fn for_faults(given: &[&str; 4]) -> Vec<(&'static str, String)> {
    let v = given.map(str::trim);
    if v.iter().all(|x| x.is_empty()) {
        return Vec::new();
    }
    const WHO: &str = "0x0000000000000000000000000000000000000001";
    let mut out = Vec::new();
    for (i, field) in FIELDS.into_iter().enumerate() {
        if v[i].is_empty() {
            if field != "seat" {
                out.push((field, t(Key::ForFill).to_string()));
            }
            continue;
        }
        let mut one = ["x", WHO, "x", ""];
        one[i] = v[i];
        if let Err(f) = For::from_fields(one[0], one[1], one[2], one[3]) {
            let said = if field == "identity" { t(Key::ForAddressShape).to_string() } else { f.human().to_string() };
            out.push((field, said));
        }
    }
    out
}

fn item_out(i: &Item, stop: Option<&Bad>) -> Value {
    let (state, bad) = match &i.state {
        _ if stop.is_some() => ("bad", stop),
        State::Coming(_) | State::Waiting | State::Sealing(_) | State::Sealed(_) => ("store", None),
        State::Ready(_) => ("ready", None),
        State::Bad(x) => ("bad", Some(x)),
    };
    let row = i.row();
    obj(vec![
        ("id", n(i.id)),
        ("at", text(row.map(originals::path_of))),
        ("name", s(&i.name)),
        ("kind", s(super::facts::kind_of(&i.name, i.dir))),
        ("photo", b(!i.dir && super::facts::is_picture(&i.name))),
        ("dir", b(i.dir)),
        ("from", s(i.from)),
        ("size", text((!i.dir).then(|| shown::words::size_say(i.size)))),
        ("bytes", n(i.size)),
        ("state", s(state)),
        ("part", opt(i.part(), n)),
        ("content", text(row.map(|r| &r.content))),
        (
            "bad",
            opt(bad, |x| {
                let (what, next, raw) = x.said();
                obj(vec![("kind", s(x.kind())), ("what", s(what)), ("next", s(next)), ("raw", s(raw))])
            }),
        ),
    ])
}

pub fn out(sh: &Shell, k: &Keep, v: &View<'_>) -> Value {
    let seen = shown::seen(sh);
    let default = match k.items.as_slice() {
        [one] => one.name.clone(),
        _ => String::new(),
    };
    let wrong = if v.asked { for_faults(&v.made_for) } else { Vec::new() };
    let gate = super::pages::may_write(sh);
    let busy = sh.tasks.in_flight(Kind::Record);
    let stopped = k.stop.as_ref();
    let last = |i: usize| (i == 0).then_some(()).and(stopped).map(|(_, _, _, f)| Bad::from(Unkept::Other(f.clone())));
    let anything_bad = stopped.is_some() || k.items.iter().any(|i| matches!(i.state, State::Bad(_)));
    let storing = k.items.iter().any(Item::moving);
    let written: Vec<Value> = k
        .written
        .iter()
        .map(|w| {
            let row = sh.rows.as_ref().and_then(|(rows, _)| rows.iter().find(|r| r.id.eq_ignore_ascii_case(&w.id)));
            obj(vec![
                ("id", s(&w.id)),
                ("name", s(row.map(|r| shown::words::human_summary(r, None)).unwrap_or_else(|| w.name.clone()))),
                ("content", s(&w.content)),
                ("dir", b(w.dir)),
                ("photo", b(!w.dir && super::facts::is_picture(&w.name))),
                ("kind", s(super::facts::kind_of(&w.name, w.dir))),
                ("state", opt(row, |r| shown::state(shown::words::lamp_label(r.lamp, false, seen.remembered_at()), "grey", r.lamp.as_str()))),
            ])
        })
        .collect();
    let many = k.written.len();
    let queued = sh.queue.len();
    let said = if many > 1 { crate::lang::fill2(Key::SaidBatch, &many.to_string(), &queued.to_string()) } else { fill1(Key::SaidQueued, &queued.to_string()) };
    obj(vec![
        ("items", list(k.items.iter().enumerate(), |(i, x)| item_out(x, last(i).as_ref()))),
        ("name", s(default)),
        ("for", obj(wrong.iter().map(|(f, w)| (*f, s(w))).collect())),
        ("can", b(gate.is_none() && !k.items.is_empty() && !anything_bad && !storing && !busy && wrong.is_empty())),
        ("gate", opt(gate, |v| v)),
        ("key", s(t(seen.anchor_key()))),
        ("auto", b(sh.settings.auto_anchor)),
        ("cost", s(seen.cost_said())),
        ("busy", b(busy)),
        ("storing", b(storing)),
        ("stop", opt(stopped, |(done, at, name, f)| s(fill3(Key::SaidBatchStopped, &done.to_string(), &at.to_string(), &format!("{name} \u{b7} {}", f.human()))))),
        ("written", Value::Arr(written)),
        ("queued", len(queued)),
        ("said", s(said)),
        ("offline", b(sh.status.is_some())),
    ])
}
