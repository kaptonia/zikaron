use crate::chain::{Faces, Known, Lane, Look, Missed, Read};
use crate::links::Brought;
use crate::reads::{Beat, Reads};
use crate::records::{Kit, Original, Stood, Taking, FILE_MOST};
use crate::sends::{Quote, Run};
use crate::say::{int, list, maybe, obj, text, texts, Fault};
use crate::shelf::{Change, Random, Shelf};
use crate::site::{Entry, Site, Task};
use crate::verify::Verify;
use crate::who::{Sealing, Who};
use std::collections::{BTreeMap, VecDeque};
use std::future::Future;
use std::rc::Rc;
use std::sync::Arc;
use zikaron::json::Value;
use zikaron_vault::keybox::{self, State};
use zikaron_vault::{Code, Trouble};
use zikaron_webread::wire::W;
use zikaron_webread::{Came, Keep, Request};

pub(crate) type Work = Box<dyn FnOnce(&mut Web) -> Go>;
pub(crate) type After = Box<dyn FnOnce(&mut Web, bool) -> Go>;

pub(crate) enum Go {
    Done,
    Then(Work),
    Save(After),
    SaveFirst(Change, After),
    Give(String, Vec<u8>, After),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Pane {
    state: String,
    fields: Vec<(&'static str, Value)>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Save {
    pub id: u64,
    pub changes: Vec<Change>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Give {
    pub id: u64,
    pub name: String,
    pub kind: &'static str,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Default)]
pub struct Turn {
    pub ask: Vec<Request>,
    pub drop: Vec<u64>,
    pub wake_ms: Option<u64>,
    pub done: bool,
    pub save: Option<Save>,
    pub give: Option<Give>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stepped {
    pub applied: String,
    pub ok: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    Words,
    File,
}

pub(crate) enum Picked {
    File(String, Vec<u8>),
    TooLong { name: String, size: u64 },
}

#[derive(Default)]
pub(crate) struct Hold {
    pub pin: Option<Text>,
    pub words: Option<Rc<crate::who::Words>>,
    pub picks: Vec<usize>,
    pub shown: Option<Vec<String>>,
    pub way: Option<Way>,
    pub file: Option<(String, Vec<u8>)>,
    pub bundle: Option<Rc<crate::who::Bundle>>,
    pub chosen: Option<String>,
    pub exported: Option<crate::who::Exported>,
    pub quick_way: Option<&'static str>,
}

pub(crate) struct Text(String);

impl Text {
    pub fn of(v: &W, k: &str) -> Text {
        Text(v.member(k).and_then(W::as_str).unwrap_or_default().to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Drop for Text {
    fn drop(&mut self) {
        zikaron_vault::wipe::wipe_string(&mut self.0);
    }
}

pub struct Web {
    pub(crate) shelf: Arc<Shelf>,
    version: String,
    pub(crate) site: Option<Site>,
    pub(crate) task: Option<Task>,
    pub(crate) here: String,
    panes: BTreeMap<&'static str, Pane>,
    fault: Option<(String, Fault)>,
    pub(crate) hold: Hold,
    pub(crate) who: Option<Who>,
    works: VecDeque<(bool, Work)>,
    save: Option<Save>,
    saving: Option<(u64, bool, After)>,
    give: Option<Give>,
    giving: Option<(u64, After)>,
    ids: u64,
    files: BTreeMap<u64, (String, Vec<u8>)>,
    reads: Reads<Box<dyn FnOnce(&mut Web)>>,
    read: Option<Read>,
    looks: BTreeMap<&'static str, u64>,
    known: Known,
    pub(crate) faces: Option<Faces>,
    pub(crate) brought: Brought,
    pub(crate) quote: Option<Quote>,
    pub(crate) run: Option<Run>,
    pub(crate) taking: Option<Taking>,
    pub(crate) picked: Option<Original>,
    pub(crate) original: Option<Original>,
    pub(crate) stood: BTreeMap<String, Stood>,
    pub(crate) kit_of: Option<String>,
    pub(crate) kit: Option<Kit>,
    pub(crate) bare: bool,
    pub(crate) verify: Verify,
    pub(crate) serial: u64,
    pub(crate) now_ms: u64,
}

const ABROAD: [&str; 2] = ["verify", "grant"];

const KEYED: [&str; 13] = ["fund", "backup", "backup-words", "backup-file", "link", "link-form", "link-account", "link-send", "link-go", "record", "record-send", "record-go", "record-kit"];

impl Web {
    pub fn new(kept: impl IntoIterator<Item = (String, Vec<u8>)>, version: &str, random: Random) -> Web {
        Web {
            shelf: Shelf::new(kept, random),
            version: version.to_string(),
            site: None,
            task: None,
            here: String::new(),
            panes: BTreeMap::new(),
            fault: None,
            hold: Hold::default(),
            who: None,
            works: VecDeque::new(),
            save: None,
            saving: None,
            give: None,
            giving: None,
            ids: 0,
            files: BTreeMap::new(),
            reads: Reads::default(),
            read: None,
            looks: BTreeMap::new(),
            known: Known::default(),
            faces: None,
            brought: Brought::default(),
            quote: None,
            run: None,
            taking: None,
            picked: None,
            original: None,
            stood: BTreeMap::new(),
            kit_of: None,
            kit: None,
            bare: false,
            verify: Verify::default(),
            serial: 0,
            now_ms: 0,
        }
    }

    pub(crate) fn secs(&self) -> u64 {
        self.now_ms / 1000
    }

    pub(crate) fn chain(&self) -> u64 {
        self.site.as_ref().map_or(0, |s| s.chain)
    }

    pub(crate) fn set(&mut self, screen: &'static str, sub: &str, fields: Vec<(&'static str, Value)>) {
        let p = self.panes.entry(screen).or_default();
        p.state = if sub.is_empty() { screen.to_string() } else { format!("{screen}.{sub}") };
        for (k, v) in fields {
            match p.fields.iter_mut().find(|(n, _)| *n == k) {
                Some(f) => f.1 = v,
                None => p.fields.push((k, v)),
            }
        }
    }

    pub(crate) fn go(&mut self, screen: &'static str, target: &str) {
        self.panes.entry(screen).or_default().state = target.to_string();
    }

    pub(crate) fn at(&self, screen: &str) -> &str {
        let s = self.panes.get(screen).map(|p| p.state.as_str()).unwrap_or_default();
        s.strip_prefix(screen).map(|r| r.trim_start_matches('.')).unwrap_or(s)
    }

    pub(crate) fn refuse(&mut self, f: Fault) {
        self.fault = Some((self.here.clone(), f));
    }

    pub(crate) fn refuse_on(&mut self, screen: &str, f: Fault) {
        self.fault = Some((screen.to_string(), f));
    }

    pub(crate) fn work(&mut self, w: impl FnOnce(&mut Web) -> Go + 'static) {
        self.works.push_back((true, Box::new(w)));
    }

    pub(crate) fn aside(&mut self, w: impl FnOnce(&mut Web) -> Go + 'static) {
        self.works.push_back((false, Box::new(w)));
    }

    pub(crate) fn busy(&self) -> bool {
        self.works.iter().any(|(asked, _)| *asked) || self.saving.as_ref().is_some_and(|(_, asked, _)| *asked) || self.giving.is_some()
    }

    fn still(&self) -> bool {
        self.works.is_empty() && self.saving.is_none() && self.giving.is_none()
    }

    pub(crate) fn take_file(&mut self, args: &W) -> Option<(String, Vec<u8>)> {
        self.files.remove(&args.member("file")?.as_u64()?)
    }

    pub(crate) fn picked_in(&mut self, args: &W) -> Option<Picked> {
        let of = args.member("file")?;
        if of.as_u64().is_some() {
            let (name, bytes) = self.take_file(args)?;
            return Some(if bytes.len() > FILE_MOST { Picked::TooLong { name, size: bytes.len() as u64 } } else { Picked::File(name, bytes) });
        }
        let (name, size) = (of.member("name")?.as_str()?.to_string(), of.member("size")?.as_u64()?);
        (size > FILE_MOST as u64).then_some(Picked::TooLong { name, size })
    }

    pub(crate) fn state(&self) -> Result<State, Trouble> {
        keybox::state(&crate::who::vault(&self.shelf))
    }

    pub(crate) fn taken(&self) -> bool {
        self.shelf.get(&zikaron_vault::places::registry_file_for(zikaron_vault::places::ACCOUNT)).is_some()
    }

    pub(crate) fn unlocked(&self) -> bool {
        self.who.is_some() && self.state() == Ok(State::Open)
    }

    pub(crate) fn look(&mut self) -> Result<(), Trouble> {
        self.who = Who::read(&self.shelf, self.chain())?;
        Ok(())
    }

    pub(crate) fn back(&mut self) {
        self.shelf.undo();
        let _ = self.look();
    }

    pub(crate) fn close(&mut self) {
        keybox::lock();
        self.who = None;
        self.hold = Hold::default();
        self.faces = None;
        self.quote = None;
        self.run = None;
        (self.taking, self.picked, self.original, self.kit_of, self.kit) = (None, None, None, None, None);
        self.stood.clear();
        self.looks.retain(|what, _| ABROAD.contains(what));
        self.known.borrow_mut().clear();
    }

    pub(crate) fn arrive(&self) -> &'static str {
        if !self.taken() {
            "start"
        } else if !self.unlocked() {
            "unlock"
        } else {
            self.next()
        }
    }

    pub(crate) fn next(&self) -> &'static str {
        self.task.as_ref().map_or("home", Task::screen)
    }

    pub(crate) fn unserved(&self) -> Vec<u64> {
        self.who.as_ref().map(|w| w.unserved(self.chain())).unwrap_or_default()
    }

    pub(crate) fn elsewhere(&self) -> Option<Fault> {
        let home = self.who.as_ref()?.home_elsewhere(self.chain())?;
        Some(Fault::new("WHomeElsewhere").args(vec![home.to_string()]))
    }

    pub fn may_write(&self) -> Result<(), Fault> {
        let Some(who) = self.who.as_ref().filter(|_| self.unlocked()) else { return Err(Fault::new("FaultWhatLocked")) };
        if let Some(f) = self.elsewhere() {
            return Err(f);
        }
        if !who.checked() {
            return Err(self.unserved_fault().unwrap_or(Fault::new("FaultWhatLedgerNotFetched")));
        }
        Ok(())
    }

    pub fn may_send(&self) -> Result<(), Fault> {
        self.may_write()?;
        match self.who.as_ref().and_then(Who::backed_at) {
            Some(_) => Ok(()),
            None => Err(Fault::new("WNeedBackup")),
        }
    }

    pub(crate) fn unserved_fault(&self) -> Option<Fault> {
        let chains: Vec<String> = self.unserved().iter().map(u64::to_string).collect();
        (!chains.is_empty()).then(|| Fault::new("WChainNotServed").args(vec![chains.join(" ")]))
    }

    pub(crate) fn failed(&mut self, screen: &'static str, sub: &str, t: Trouble) -> Go {
        self.shelf.undo();
        self.set(screen, sub, Vec::new());
        self.refuse(t.into());
        Go::Done
    }

    pub(crate) fn save_then(done: impl FnOnce(&mut Web) -> Go + 'static, lost: impl FnOnce(&mut Web) -> Go + 'static) -> Go {
        Go::Save(Box::new(move |w, took| if took { done(w) } else { lost(w) }))
    }

    pub(crate) fn seal_all(&mut self, mut s: Sealing, then: impl FnOnce(&mut Web, Sealing) -> Go + 'static, lost: impl FnOnce(&mut Web, Trouble) -> Go + 'static) -> Go {
        match s.one_more(&self.shelf) {
            Ok(true) => then(self, s),
            Ok(false) => Go::Then(Box::new(move |w| w.seal_all(s, then, lost))),
            Err(t) => lost(self, t),
        }
    }

    pub(crate) fn with_pin(&mut self, pin: Text, opens: bool, then: impl FnOnce(&mut Web, Result<(), Trouble>) -> Go + 'static) -> Go {
        let vault = crate::who::vault(&self.shelf);
        let ask = move |pin: &Text| if opens { keybox::unlock(&vault, pin.as_str()) } else { keybox::check_pin(&vault, pin.as_str()) };
        self.shelf.stop_at_the_first_write();
        let said = ask(&pin);
        let Some((key, Some(bytes))) = self.shelf.first_write() else { return then(self, said) };
        Go::SaveFirst((key.clone(), Some(bytes.clone())), Box::new(move |w, took| {
            if !took {
                return then(w, Err(Trouble::new(Code::Denied, key)));
            }
            Go::Then(Box::new(move |w| {
                w.shelf.first_write_landed(key, bytes);
                let said = ask(&pin);
                w.shelf.first_write();
                if matches!(w.state(), Ok(State::LockedOut)) {
                    w.close();
                }
                Go::Save(Box::new(move |w, _| then(w, said)))
            }))
        }))
    }

    fn run(&mut self, asked: bool, go: Go) {
        let mut go = go;
        loop {
            match go {
                Go::Done => return,
                Go::Then(w) => return self.works.push_front((asked, w)),
                Go::Save(after) => {
                    let changes = self.shelf.leave();
                    if changes.is_empty() {
                        go = after(self, true);
                        continue;
                    }
                    self.ids += 1;
                    self.save = Some(Save { id: self.ids, changes });
                    let settle: After = Box::new(move |w, took| {
                        w.shelf.landed(took);
                        after(w, took)
                    });
                    self.saving = Some((self.ids, asked, settle));
                    return;
                }
                Go::SaveFirst(change, after) => {
                    self.ids += 1;
                    self.save = Some(Save { id: self.ids, changes: vec![change] });
                    self.saving = Some((self.ids, asked, after));
                    return;
                }
                Go::Give(name, bytes, after) => {
                    self.ids += 1;
                    self.give = Some(Give { id: self.ids, name, kind: "application/octet-stream", bytes });
                    self.giving = Some((self.ids, after));
                    return;
                }
            }
        }
    }

    pub fn file(&mut self, name: &str, bytes: Vec<u8>) -> u64 {
        self.ids += 1;
        self.files.insert(self.ids, (name.to_string(), bytes));
        self.ids
    }

    pub fn saved(&mut self, id: u64, took: bool, now_ms: u64) -> Turn {
        self.now_ms = self.now_ms.max(now_ms);
        if let Some((_, asked, after)) = self.saving.take_if(|(i, _, _)| *i == id) {
            let go = after(self, took);
            self.run(asked, go);
        }
        self.turn(None)
    }

    pub fn given(&mut self, id: u64, took: bool, now_ms: u64) -> Turn {
        self.now_ms = self.now_ms.max(now_ms);
        if let Some((_, after)) = self.giving.take_if(|(i, _)| *i == id) {
            let go = after(self, took);
            self.run(true, go);
        }
        self.turn(None)
    }

    pub fn tick(&mut self, now_ms: u64) -> Turn {
        self.now_ms = self.now_ms.max(now_ms);
        if self.saving.is_none() && self.giving.is_none() {
            if let Some((asked, w)) = self.works.pop_front() {
                let go = w(self);
                self.run(asked, go);
            }
        }
        self.turn(None)
    }

    pub fn answer(&mut self, ticket: u64, came: Came, now_ms: u64) -> Turn {
        self.now_ms = self.now_ms.max(now_ms);
        self.turn(Some((ticket, came)))
    }

    fn turn(&mut self, answer: Option<(u64, Came)>) -> Turn {
        let Beat { mut ask, mut drop, mut wake_ms, done } = self.reads.beat(self.now_ms, answer);
        let finished = !done.is_empty();
        for d in done {
            d(self);
        }
        if finished && !self.reads.idle() {
            let more = self.reads.beat(self.now_ms, None);
            ask.extend(more.ask);
            drop.extend(more.drop);
            wake_ms = more.wake_ms;
        }
        let waits = self.saving.is_some() || self.giving.is_some();
        if !self.works.is_empty() && !waits {
            wake_ms = Some(self.now_ms);
        }
        Turn { ask, drop, wake_ms, done: self.reads.idle() && self.still(), save: self.save.take(), give: self.give.take() }
    }

    pub fn page(&self, name: &str) -> Option<Value> {
        if name == "zk" {
            return Some(self.zk());
        }
        let p = self.panes.get(name)?;
        let mut m: Vec<(&str, Value)> = vec![("state", text(p.state.clone()))];
        m.extend(p.fields.iter().cloned());
        if let Some((_, f)) = self.fault.as_ref().filter(|(at, _)| at == name) {
            m.push(("fault", f.value()));
        }
        Some(obj(m))
    }

    fn zk(&self) -> Value {
        let who = self.who.as_ref().filter(|_| self.unlocked());
        obj(vec![
            ("identity", maybe(who, |w| text(w.id.clone()))),
            ("taken", Value::Bool(self.taken())),
            ("unlocked", Value::Bool(who.is_some())),
            ("checked", Value::Bool(who.is_none_or(Who::checked))),
            ("words", Value::Bool(who.is_none_or(|w| w.words))),
            ("backup", obj(vec![("at", maybe(who.and_then(Who::backed_at), int)), ("since", int(who.map_or(0, Who::since_backup) as u64))])),
            ("read", maybe(self.read.as_ref(), read_value)),
            ("task", maybe(self.task.as_ref(), Task::value)),
            ("flying", Value::Bool(self.busy() || self.run.as_ref().is_some_and(Run::flying))),
            ("quick", text(self.quick_word())),
            ("version", text(self.version.clone())),
            ("registry", text(self.site.as_ref().and_then(Site::row).map(|r| r.registry.to_string()).unwrap_or_default())),
        ])
    }

    fn quick_word(&self) -> &'static str {
        match (self.shelf.get(crate::quick::KEY).is_some(), self.site.as_ref().is_some_and(|s| s.quick)) {
            (true, true) => "on",
            (false, true) => "off",
            _ => "none",
        }
    }

    fn start(&mut self, args: &W) -> bool {
        let quick = args.member("quick").is_some_and(|q| zikaron_webread::wire::write(q) == "true");
        let Some(site) = args.member("site").and_then(|s| Site::read(s, quick)).filter(|s| s.row().is_some()) else { return false };
        self.site = Some(site);
        match Entry::read(args.member("entry")) {
            Entry::None => {}
            Entry::Unread => self.set("site-entry", "bad-params", Vec::new()),
            Entry::Task(t) => {
                let refused = t.back == "refused";
                self.task = Some(t);
                if refused {
                    self.set("site-entry", "back-refused", Vec::new());
                } else {
                    let to = self.arrive();
                    self.go("site-entry", to);
                }
            }
        }
        true
    }

    fn leave(&mut self, to: &str) {
        if to != "new-words" && to != "new-check" {
            self.hold.shown = None;
        }
        for p in ["new-words", "backup-words"] {
            if p != to {
                if let Some(p) = self.panes.get_mut(p) {
                    for f in p.fields.iter_mut().filter(|(k, _)| *k == "words") {
                        f.1 = Value::Null;
                    }
                }
            }
        }
    }

    pub fn step(&mut self, name: &str, args: &[u8], now_ms: u64) -> Stepped {
        let said = self.stepped(name, args, now_ms);
        self.files.clear();
        said
    }

    fn stepped(&mut self, name: &str, args: &[u8], now_ms: u64) -> Stepped {
        self.now_ms = self.now_ms.max(now_ms);
        let no = Stepped { applied: String::new(), ok: false };
        let yes = Stepped { applied: name.to_string(), ok: true };
        let Some(args) = zikaron_webread::wire::parse(if args.is_empty() { b"{}" } else { args }) else { return no };
        match name {
            "Start" => return if self.start(&args) { yes } else { no },
            "EntryDone" => {
                self.task = None;
                return yes;
            }
            _ => {}
        }
        if self.site.is_none() {
            return no;
        }
        if name == "Open" {
            let Some(screen) = args.member("screen").and_then(W::as_str) else { return no };
            self.fault = None;
            self.leave(screen);
            self.here = screen.to_string();
            if KEYED.contains(&screen) && !self.unlocked() {
                let Some(known) = KEYED.into_iter().find(|k| *k == screen) else { return no };
                let to = if self.taken() { "unlock" } else { "start" };
                self.go(known, to);
                return yes;
            }
            let asked = args.member("args").cloned().unwrap_or(W::of(zikaron_webread::wire::Body::Null));
            return if self.open(screen, &asked) { yes } else { no };
        }
        if self.busy() {
            return no;
        }
        self.fault = None;
        let here = if name == "DropFresh" { "new-words".to_string() } else { self.here.clone() };
        if self.act(&here, name, &args) {
            return yes;
        }
        if name == "refresh" {
            self.look_at_the_chain(|_| {});
            return yes;
        }
        no
    }

    pub(crate) fn look_for<T: 'static, F: Future<Output = Result<T, Missed>> + 'static>(&mut self, what: &'static str, work: impl FnOnce(Look) -> F, then: impl FnOnce(&mut Web, Result<T, Missed>, Read) + 'static) {
        self.look_out(what, work, then);
    }

    pub(crate) fn look_out<T: 'static, F: Future<Output = Result<T, Missed>> + 'static>(&mut self, what: &'static str, work: impl FnOnce(Look) -> F, then: impl FnOnce(&mut Web, Result<T, Missed>, Read) + 'static) -> bool {
        let Some(lane) = self.site.as_ref().and_then(|s| Lane::of(s, self.known.clone())) else { return false };
        let keep = self.who.as_ref().filter(|_| self.unlocked() && !ABROAD.contains(&what)).map(|w| w.logs.clone() as Rc<dyn Keep>);
        self.ids += 1;
        let token = self.ids;
        self.looks.insert(what, token);
        self.reads.start(keep, move |asker| {
            let look = Look::new(asker, lane);
            let work = work(look.clone());
            async move {
                let got = work.await;
                let read = look.read(got.as_ref().err());
                let done: Box<dyn FnOnce(&mut Web)> = Box::new(move |w: &mut Web| {
                    if w.looks.get(what) != Some(&token) {
                        return;
                    }
                    w.looks.remove(what);
                    w.read = Some(read.clone());
                    w.keep_logs();
                    then(w, got, read);
                });
                done
            }
        });
        true
    }

    pub(crate) fn look_no_more(&mut self, what: &str) {
        self.looks.remove(what);
    }

    pub(crate) fn looking(&self, what: &str) -> bool {
        self.looks.contains_key(what)
    }

    fn keep_logs(&mut self) {
        if self.who.as_ref().is_some_and(|w| w.logs.take_changed()) {
            self.aside(|w| {
                if let Some(who) = w.who.as_ref() {
                    let _ = who.put_logs(&w.shelf);
                }
                Go::Save(Box::new(|_, _| Go::Done))
            });
        }
    }

    pub(crate) fn look_at_the_chain(&mut self, then: impl FnOnce(&mut Web) + 'static) {
        self.look_for("head", |look| async move { look.head_time().await }, |w, _, _| then(w));
    }
}

pub(crate) fn read_value(r: &Read) -> Value {
    obj(vec![("state", text(r.state)), ("agreed", int(r.agreed as u64)), ("silent", texts(&r.silent)), ("at", maybe(r.at, int))])
}

pub(crate) fn picks(p: &[usize]) -> Value {
    list(p, |x| int(*x as u64))
}
