use crate::chain::{bare, Checked};
use crate::say::{int, maybe, text, texts, Fault};
use crate::sends::Road;
use crate::web::{picks, read_value, Go, Text, Way, Web};
use crate::who::{self, Bundle, Sealing, Words};
use std::rc::Rc;
use zikaron::json::Value;
use zikaron_ledger::book::{self, Kind};
use zikaron_vault::backup::{self, Known, PASSWORD_MIN};
use zikaron_vault::family::WORDS;
use zikaron_vault::keybox::{self, PinTrouble, State};
use zikaron_vault::{unfetched, words, Code, Trouble};
use zikaron_webread::wire::W;

pub const PASSWORD_MAX: usize = 1024;

const PICKED: usize = 3;

fn list(v: &W, k: &str) -> Vec<String> {
    v.member(k).and_then(W::as_arr).map(|xs| xs.iter().map(|x| x.as_str().unwrap_or_default().trim().to_ascii_lowercase()).collect()).unwrap_or_default()
}

fn pin_state(pin: &str) -> Option<&'static str> {
    match keybox::pin_trouble(pin)? {
        PinTrouble::Shape => Some("shape"),
        PinTrouble::AllSame | PinTrouble::Run | PinTrouble::DateLike => Some("simple"),
    }
}

enum Import {
    File(Rc<Bundle>, String),
    Words(Rc<Words>),
}

impl Import {
    fn sealing(&self) -> Result<Sealing, Trouble> {
        match self {
            Import::File(b, id) => b.sealing(id),
            Import::Words(w) => Sealing::of_words(w),
        }
    }
}

impl Web {
    pub(crate) fn open(&mut self, screen: &str, args: &W) -> bool {
        const LINKING: [&str; 11] = ["link", "link-form", "link-account", "link-send", "link-go", "link-done", "fund", "record", "record-send", "record-go", "record-kit"];
        if let Some(at) = LINKING.into_iter().find(|p| *p == screen).filter(|_| self.who.as_ref().is_some_and(|w| w.checked() && !w.rooted())) {
            self.go(at, "home");
            return true;
        }
        match screen {
            "start" => {
                let to = self.arrive();
                match to {
                    "start" => self.set("start", "", Vec::new()),
                    "unlock" => self.go("start", "unlock"),
                    _ => self.go("start", "home"),
                }
            }
            "new-pin" => {
                if self.taken() {
                    self.go("new-pin", "home");
                } else {
                    self.hold.pin = None;
                    self.hold.way = None;
                    self.set("new-pin", "", Vec::new());
                }
            }
            "quick" => self.open_quick(args.member("way").and_then(W::as_str)),
            "link" => self.open_link(),
            "link-form" => self.open_form(),
            "link-account" => self.set("link-account", "", vec![("ch", Value::Null)]),
            "link-send" => self.open_send(Road::Link),
            "link-go" => self.open_go(Road::Link),
            "verify" => self.open_verify(),
            "verify-grant" => self.open_grant(),
            "record" => self.open_record(),
            "record-send" => self.open_send(Road::Record),
            "record-go" => self.open_go(Road::Record),
            "record-kit" => self.open_kit(args.member("record").and_then(W::as_str)),
            "link-done" => {
                if self.page("link-done").is_none() {
                    self.go("link-done", "link");
                }
            }
            "fund" => self.open_fund(),
            "new-words" => {
                self.hold.shown = None;
                if self.hold.words.is_none() {
                    self.go("new-words", "start");
                } else {
                    self.set("new-words", "covered", vec![("words", Value::Null)]);
                }
            }
            "new-check" => {
                if self.hold.words.is_none() {
                    self.go("new-check", "start");
                } else {
                    let p = picks(&self.hold.picks);
                    self.set("new-check", "", vec![("picks", p), ("bad", picks(&[]))]);
                }
            }
            "new-ledger" => match self.who.as_ref().filter(|w| self.unlocked() && !w.rooted()).map(|w| w.id.clone()) {
                Some(id) => self.set("new-ledger", "", vec![("address", text(id))]),
                None => {
                    let to = self.arrive();
                    self.go("new-ledger", to);
                }
            },
            "new-done" => {
                if self.unlocked() {
                    self.set("new-done", "", Vec::new());
                } else {
                    let to = self.arrive();
                    self.go("new-done", to);
                }
            }
            "import" => self.set("import", "", Vec::new()),
            "import-words" => self.set("import-words", "", vec![("at", Value::Null)]),
            "import-file" => {
                if self.at("import-file") != "opened" || self.hold.bundle.is_none() {
                    self.hold.bundle = None;
                    self.hold.file = None;
                    self.set("import-file", "", vec![("name", Value::Null), ("address", Value::Null), ("choices", texts::<String>(&[])), ("identities", int(0u64)), ("entries", int(0u64)), ("records", int(0u64))]);
                }
            }
            "import-pin" => match self.hold.way.clone() {
                Some(way) => {
                    self.hold.pin = None;
                    self.set("import-pin", "", vec![("way", text(if way == Way::Words { "words" } else { "file" }))]);
                }
                None => self.go("import-pin", "import"),
            },
            "import-check" => self.open_check(),
            "backup" => self.set("backup", "", Vec::new()),
            "backup-words" => {
                let has = self.who.as_ref().is_some_and(|w| w.words);
                self.set("backup-words", if has { "ask" } else { "none" }, vec![("left", Value::Null), ("words", Value::Null)]);
            }
            "backup-file" => {
                self.hold.exported = None;
                let (entries, records) = self.who.as_ref().map_or((0, 0), |w| (w.entries(), w.records()));
                let name = format!("{}.{}", backup::file_stem(self.secs()), backup::EXT);
                self.set("backup-file", "", vec![("name", text(name)), ("entries", int(entries as u64)), ("records", int(records as u64)), ("left", Value::Null), ("stage", int(0u64))]);
            }
            "unlock" => self.open_gate(),
            "home" => self.open_home(),
            "settings" => self.set("settings", "", Vec::new()),
            "about" => self.set("about", "", Vec::new()),
            "site-entry" => {
                if self.at("site-entry").is_empty() {
                    let to = self.arrive();
                    self.go("site-entry", to);
                }
            }
            "site-share" => {
                if !self.unlocked() {
                    let to = self.arrive();
                    self.go("site-share", to);
                } else {
                    let refused = self.task.as_ref().is_some_and(|t| t.back == "refused");
                    self.set("site-share", if refused { "refused" } else { "" }, Vec::new());
                }
            }
            _ => return false,
        }
        true
    }

    fn open_gate(&mut self) {
        let gate = |w: &Web| vec![("left", Value::Null), ("quick", w.quick_gate()), ("detail", Value::Null)];
        if !self.taken() {
            return self.go("unlock", "start");
        }
        match self.state() {
            Ok(State::Open) if self.who.is_some() => self.go("unlock", "home"),
            Ok(State::LockedOut) => self.set("unlock", "dead", vec![("left", int(0u64)), ("quick", Value::Null), ("detail", Value::Null)]),
            _ => {
                let g = gate(self);
                self.set("unlock", "", g)
            }
        }
    }

    fn open_home(&mut self) {
        if !self.unlocked() {
            let to = if self.taken() { "unlock" } else { "start" };
            return self.go("home", to);
        }
        let Some(who) = self.who.as_ref() else { return };
        if !who.rooted() && who.checked() {
            return self.go("home", "new-ledger");
        }
        self.resume();
        self.show_home();
    }

    fn show_home(&mut self) {
        let ((waits, elsewhere), (recent, unread)) = (self.pending(), self.recent());
        self.set("home", "", vec![("pending", waits), ("recent", recent), ("desktop", int(elsewhere))]);
        if unread {
            self.read_stood();
        }
    }

    fn open_check(&mut self) {
        let Some(who) = self.who.as_ref().filter(|_| self.unlocked()) else {
            let to = self.arrive();
            return self.go("import-check", to);
        };
        let (here, pile, own) = (who.entries(), who.items.clone(), who.office.current);
        let blank = vec![("read", Value::Null), ("onChain", int(0u64)), ("here", int(here as u64)), ("newer", int(0u64))];
        if let Some(f) = self.elsewhere().or_else(|| self.unserved_fault()) {
            self.set("import-check", "unread", blank);
            return self.refuse_on("import-check", f);
        }
        self.set("import-check", "reading", blank);
        self.look_for(
            "check",
            move |look| async move { look.ledger(&pile, &own).await },
            |w, got, read| {
                w.set("import-check", "reading", vec![("read", read_value(&read))]);
                match got {
                    Err(_) => w.set("import-check", "unread", Vec::new()),
                    Ok(c) => w.aside(move |w| w.checked_against(c)),
                }
            },
        );
    }

    fn checked_against(&mut self, c: Checked) -> Go {
        self.note_stood(&c);
        let (shelf, chain) = (self.shelf.clone(), self.chain());
        let Some(who) = self.who.as_mut() else { return Go::Done };
        let newer = c.missing.len();
        for (id, f) in who.items.iter().filter_map(|b| book::check(b).ok()).map(|e| e.id_hex()).filter_map(|id| c.first.get(&bare(&id)).map(|f| (id, f))) {
            if who.queue.step_on(&id, chain).is_some() {
                who.queue.included_out(&[id], &f.tx, chain, f.block);
            }
        }
        let mark = (newer > 0).then(|| unfetched::State::lacking(&c.missing));
        let kept = match who.mark == mark {
            true => Ok(()),
            false => who.mark_as(&shelf, mark),
        };
        if let Err(t) = kept.and_then(|()| who.put_queue(&shelf)) {
            self.back();
            return self.failed("import-check", "unread", t);
        }
        Web::save_then(
            move |w| {
                w.set("import-check", if newer > 0 { "behind" } else { "ok" }, vec![("onChain", int(c.first.len() as u64)), ("newer", int(newer as u64))]);
                w.resume();
                Go::Done
            },
            |w| {
                w.back();
                w.set("import-check", "unread", Vec::new());
                w.refuse_on("import-check", Fault::new("WNotStored").next("WNotStoredNext"));
                Go::Done
            },
        )
    }

    pub(crate) fn missed(&mut self, screen: &'static str, sub: &str, t: Trouble) {
        match t.code {
            Code::PinWrong if t.tail == "0" => self.dead(screen),
            Code::LockedOut => self.dead(screen),
            Code::PinWrong => self.set(screen, sub, vec![("left", maybe(t.tail.parse::<u64>().ok(), int))]),
            Code::Denied => {
                self.set(screen, sub, vec![("left", Value::Null)]);
                self.refuse(Fault::new("WNotStored").next("WNotStoredNext"));
            }
            _ => {
                self.set(screen, sub, vec![("left", Value::Null)]);
                self.refuse(t.into());
            }
        }
    }

    fn dead(&mut self, screen: &'static str) {
        self.close();
        self.set("unlock", "dead", vec![("left", int(0u64)), ("quick", Value::Null), ("detail", Value::Null)]);
        if screen != "unlock" {
            self.go(screen, "unlock");
        }
    }

    pub(crate) fn act(&mut self, here: &str, name: &str, args: &W) -> bool {
        match here {
            "new-pin" => self.act_pin("new-pin", name, args),
            "import-pin" => self.act_pin("import-pin", name, args),
            "quick" => self.act_quick(name, args),
            "new-words" => self.act_words(name),
            "new-check" => self.act_new_check(name, args),
            "new-ledger" => self.act_ledger(name, args),
            "import-words" => self.act_import_words(name, args),
            "import-file" => self.act_import_file(name, args),
            "import-check" => match (name, self.at("import-check")) {
                ("site-continue", "ok") => {
                    let to = self.next();
                    self.go("import-check", to);
                    true
                }
                ("refresh", "unread") => {
                    self.open_check();
                    true
                }
                _ => false,
            },
            "link" if name == "refresh" && self.at("link").is_empty() => {
                self.open_link();
                true
            }
            "link-form" => self.act_form(name, args),
            "link-account" => self.act_account(name, args),
            "link-send" => self.act_send(Road::Link, name),
            "link-go" => self.act_go(Road::Link, name),
            "verify" => self.act_verify(name, args),
            "verify-grant" => self.act_grant(name, args),
            "record" => self.act_record(name, args),
            "record-send" => self.act_send(Road::Record, name),
            "record-go" => self.act_go(Road::Record, name),
            "record-kit" => self.act_kit(name, args),
            "fund" => self.act_fund(name, args),
            "backup-words" => self.act_backup_words(name, args),
            "backup-file" => self.act_backup_file(name, args),
            "unlock" => self.act_gate(name, args),
            "home" => match name {
                "site-continue" => {
                    let to = self.next();
                    self.go("home", to);
                    true
                }
                "send-all" if matches!(self.at("home"), "" | "syncing") => {
                    self.act_send_all();
                    true
                }
                "refresh" if self.at("home").is_empty() => {
                    self.set("home", "syncing", Vec::new());
                    self.look_at_the_chain(|w| {
                        if w.at("home") == "syncing" {
                            w.open_home();
                        }
                    });
                    true
                }
                _ => false,
            },
            "settings" => match name {
                "Lock" if self.unlocked() => {
                    self.close();
                    self.go("settings", "unlock");
                    true
                }
                "quick-off" if self.unlocked() => {
                    self.quick_off();
                    true
                }
                _ => false,
            },
            "site-entry" if name == "entry-go" => {
                let to = self.arrive();
                self.go("site-entry", to);
                true
            }
            _ => false,
        }
    }

    fn act_pin(&mut self, screen: &'static str, name: &str, args: &W) -> bool {
        match (name, self.at(screen)) {
            ("pin-first", "" | "shape" | "simple") => {
                let pin = Text::of(args, "pin");
                match pin_state(pin.as_str()) {
                    Some(bad) => self.set(screen, bad, Vec::new()),
                    None => {
                        self.hold.pin = Some(pin);
                        self.set(screen, "again", Vec::new());
                    }
                }
            }
            ("pin-back", "again" | "differ") => {
                self.hold.pin = None;
                self.set(screen, "", Vec::new());
            }
            ("SetPin", "again" | "differ") => {
                let again = Text::of(args, "pin");
                match self.hold.pin.take() {
                    Some(pin) if pin.as_str() == again.as_str() => {
                        self.set(screen, "busy", Vec::new());
                        self.work(move |w| if screen == "new-pin" { w.pin_for_new(pin) } else { w.pin_for_import(pin) });
                    }
                    first => {
                        self.hold.pin = first;
                        self.set(screen, "differ", Vec::new());
                    }
                }
            }
            _ => return false,
        }
        true
    }

    fn empty_vault(&mut self, pin: &str) -> Result<(), Trouble> {
        let v = who::vault(&self.shelf);
        if keybox::state(&v)? != State::Absent {
            keybox::reset_empty(&v)?;
        }
        self.shelf.drop_key(crate::quick::KEY);
        keybox::set_pin(&v, pin)
    }

    fn pin_for_new(&mut self, pin: Text) -> Go {
        let made = self.empty_vault(pin.as_str()).and_then(|()| Words::fresh(&self.shelf)).and_then(|w| Ok((w, self.pick_three()?)));
        let (w, three) = match made {
            Ok(x) => x,
            Err(t) => {
                keybox::lock();
                return self.failed("new-pin", "", t);
            }
        };
        Web::save_then(
            move |web| {
                web.hold.words = Some(Rc::new(w));
                web.hold.picks = three;
                web.go("new-pin", "new-words");
                Go::Done
            },
            |web| {
                keybox::lock();
                web.not_stored("new-pin")
            },
        )
    }

    fn not_stored(&mut self, screen: &'static str) -> Go {
        self.set(screen, "", Vec::new());
        self.refuse(Fault::new("WStoreFail").next("WStoreFailNext"));
        Go::Done
    }

    fn pick_three(&self) -> Result<Vec<usize>, Trouble> {
        let limit = 256 - (256 % WORDS);
        let mut got: Vec<usize> = Vec::new();
        while got.len() < PICKED {
            let mut raw = [0u8; 16];
            self.shelf.fill(&mut raw)?;
            for b in raw.into_iter().map(usize::from).filter(|b| *b < limit) {
                if got.len() < PICKED && !got.contains(&(b % WORDS)) {
                    got.push(b % WORDS);
                }
            }
        }
        got.sort_unstable();
        Ok(got)
    }

    fn act_words(&mut self, name: &str) -> bool {
        match (name, self.at("new-words")) {
            ("RevealWords", "covered") => {
                let Some(w) = self.hold.words.as_ref().map(|w| w.list()) else { return false };
                self.set("new-words", "", vec![("words", texts(&w))]);
                self.hold.shown = Some(w);
            }
            ("HideWords", "") => self.set("new-words", "covered", vec![("words", Value::Null)]),
            ("words-copied", "") => self.go("new-words", "new-check"),
            ("DropFresh", _) if self.hold.words.is_some() => {
                self.hold.words = None;
                self.hold.shown = None;
                self.work(|w| {
                    w.shelf.drop_key(crate::quick::KEY);
                    if let Err(t) = keybox::reset_empty(&who::vault(&w.shelf)) {
                        return w.failed("new-words", "covered", t);
                    }
                    Go::Save(Box::new(|w, _| {
                        w.close();
                        w.go("new-words", "start");
                        Go::Done
                    }))
                });
            }
            _ => return false,
        }
        true
    }

    fn act_new_check(&mut self, name: &str, args: &W) -> bool {
        if name != "ConfirmIdentity" || !matches!(self.at("new-check"), "" | "wrong") {
            return false;
        }
        let Some(want) = self.hold.words.as_ref().map(|w| w.list()) else { return false };
        let given = list(args, "words");
        let bad: Vec<usize> = self.hold.picks.iter().copied().filter(|i| given.get(*i) != want.get(*i)).collect();
        if !bad.is_empty() {
            self.set("new-check", "wrong", vec![("bad", picks(&bad))]);
            return true;
        }
        self.set("new-check", "busy", vec![("bad", picks(&[]))]);
        let Some(words) = self.hold.words.clone() else { return false };
        self.work(move |w| {
            let sealing = match Sealing::of_words(&words) {
                Ok(s) => s,
                Err(t) => return w.failed("new-check", "", t),
            };
            w.seal_all(sealing, move |w, s| w.words_kept(&words, s), |w, t| w.failed("new-check", "", t))
        });
        true
    }

    fn words_kept(&mut self, words: &Words, sealing: Sealing) -> Go {
        let row = self.site.as_ref().and_then(|s| s.row());
        if let Err(t) = who::add_words(&self.shelf, words, sealing, row, false, self.secs()) {
            return self.failed("new-check", "", t);
        }
        Web::save_then(
            |w| {
                if let Err(t) = w.look() {
                    return w.failed("new-check", "", t);
                }
                w.hold = Default::default();
                w.go("new-check", "new-ledger");
                Go::Done
            },
            |w| w.not_stored("new-check"),
        )
    }

    fn act_ledger(&mut self, name: &str, args: &W) -> bool {
        if name != "Genesis" || !matches!(self.at("new-ledger"), "" | "store-fail") {
            return false;
        }
        if let Err(f) = self.may_write() {
            self.refuse(f);
            return true;
        }
        let statement = args.member("statement").and_then(W::as_str).unwrap_or_default().to_string();
        self.set("new-ledger", "busy", Vec::new());
        self.work(move |w| {
            let (shelf, now) = (w.shelf.clone(), w.secs());
            let Some(who) = w.who.as_mut() else { return Go::Done };
            if let Err(t) = who.write(&shelf, Kind::Genesis.as_str(), book::genesis_body(&statement, None), now) {
                w.back();
                return w.failed("new-ledger", "", t);
            }
            Web::save_then(
                |w| {
                    let to = if w.offer_quick("new") { "quick" } else { "new-done" };
                    w.go("new-ledger", to);
                    Go::Done
                },
                |w| {
                    w.back();
                    w.set("new-ledger", "store-fail", Vec::new());
                    Go::Done
                },
            )
        });
        true
    }

    fn act_import_words(&mut self, name: &str, args: &W) -> bool {
        if name != "ImportIdentity" {
            return false;
        }
        let mut given: Vec<String> = list(args, "words").into_iter().filter(|w| !w.is_empty()).collect();
        let sub = if given.len() != WORDS {
            Some(("count", Value::Null))
        } else if let Some(i) = given.iter().position(|w| !words::listed(w)) {
            Some(("unlisted", int((i + 1) as u64)))
        } else {
            let mut line = given.join(" ");
            let read = words::entropy_of(&line);
            zikaron_vault::wipe::wipe_string(&mut line);
            match read {
                Ok(e) => {
                    let w = Words(e);
                    if self.unlocked() {
                        self.go("import-words", "home");
                        return true;
                    }
                    self.hold.bundle = None;
                    self.hold.chosen = None;
                    self.hold.words = Some(Rc::new(w));
                    self.hold.way = Some(Way::Words);
                    None
                }
                Err(_) => Some(("invalid", Value::Null)),
            }
        };
        given.iter_mut().for_each(zikaron_vault::wipe::wipe_string);
        match sub {
            Some((s, at)) => self.set("import-words", s, vec![("at", at)]),
            None => self.go("import-words", "import-pin"),
        }
        true
    }

    fn act_import_file(&mut self, name: &str, args: &W) -> bool {
        match (name, self.at("import-file")) {
            ("pick-backup", "" | "picked" | "bad-pass" | "not-ours" | "too-new" | "opened" | "many") => {
                let Some((file, bytes)) = self.take_file(args) else { return false };
                let ours = file.ends_with(&format!(".{}", backup::EXT));
                self.set("import-file", if ours { "picked" } else { "not-ours" }, vec![("name", text(file.clone()))]);
                self.hold.bundle = None;
                self.hold.file = ours.then_some((file, bytes));
            }
            ("PeekBackup", "picked" | "bad-pass") => {
                let password = Text::of(args, "password");
                self.set("import-file", "busy", Vec::new());
                self.work(move |w| {
                    let Some((_, bytes)) = w.hold.file.as_ref() else { return Go::Done };
                    let read = Bundle::open(bytes, password.as_str());
                    match read {
                        Ok(b) => w.peeked(b),
                        Err(f) => {
                            let sub = match f.what {
                                Known::BackupPassword => "bad-pass",
                                Known::BackupTooNew => "too-new",
                                Known::BackupNotOurs | Known::BackupShape => "not-ours",
                            };
                            w.set("import-file", sub, Vec::new());
                        }
                    }
                    Go::Done
                });
            }
            ("pick-identity", "many") => {
                let Some(id) = args.member("address").and_then(W::as_str).map(str::to_string) else { return false };
                if !self.hold.bundle.as_ref().is_some_and(|b| b.writers().contains(&id)) {
                    return false;
                }
                self.choose(id);
            }
            _ => return false,
        }
        true
    }

    fn peeked(&mut self, b: Bundle) {
        let ids = b.writers();
        let n = b.identities();
        self.hold.bundle = Some(Rc::new(b));
        self.set("import-file", "many", vec![("choices", texts(&ids)), ("identities", int(n as u64)), ("address", Value::Null)]);
        match ids.as_slice() {
            [] => {
                self.hold.bundle = None;
                self.set("import-file", "not-ours", Vec::new());
                self.refuse(Fault::new("WBackupNoWriter"));
            }
            [one] => self.choose(one.clone()),
            _ => {}
        }
    }

    fn choose(&mut self, id: String) {
        let Some(c) = self.hold.bundle.as_ref().map(|b| b.content(&id)) else { return };
        self.set("import-file", "opened", vec![("address", text(id.clone())), ("entries", int(c.entries as u64)), ("records", int(c.records as u64))]);
        self.hold.chosen = Some(id);
        self.hold.words = None;
        self.hold.way = Some(Way::File);
    }

    fn pin_for_import(&mut self, pin: Text) -> Go {
        if self.taken() {
            let newer = self.who.as_ref().zip(self.hold.bundle.as_ref()).is_some_and(|(w, b)| self.unlocked() && !w.checked() && self.hold.chosen.as_ref() == Some(&w.id) && b.holds_all(&w.id, &w.items));
            if !newer {
                return self.pin_again(pin);
            }
            self.shelf.keys().iter().for_each(|k| self.shelf.drop_key(k));
        }
        let from = match (self.hold.bundle.clone(), self.hold.chosen.clone(), self.hold.words.clone()) {
            (Some(b), Some(id), _) => Ok(Import::File(b, id)),
            (_, _, Some(w)) => Ok(Import::Words(w)),
            _ => Err(Trouble::new(Code::ContentShape, "import")),
        };
        let lost = |w: &mut Web, t: Trouble| {
            w.close();
            w.failed("import-pin", "", t)
        };
        let begun = self.empty_vault(pin.as_str()).and(from).and_then(|from| Ok((from.sealing()?, from)));
        match begun {
            Err(t) => lost(self, t),
            Ok((sealing, from)) => Go::Then(Box::new(move |w| w.seal_all(sealing, move |w, s| w.brought_in(from, s), lost))),
        }
    }

    fn brought_in(&mut self, from: Import, sealing: Sealing) -> Go {
        let done = match &from {
            Import::File(b, id) => b.land(&self.shelf, id, sealing),
            Import::Words(w) => who::add_words(&self.shelf, w, sealing, self.site.as_ref().and_then(|s| s.row()), true, self.secs()),
        };
        if let Err(t) = done {
            self.close();
            return self.failed("import-pin", "", t);
        }
        Web::save_then(
            |w| w.imported(),
            |w| {
                w.close();
                w.not_stored("import-pin")
            },
        )
    }

    fn imported(&mut self) -> Go {
        if let Err(t) = self.look() {
            return self.failed("import-pin", "", t);
        }
        self.hold = Default::default();
        let to = if self.offer_quick("import") { "quick" } else { "import-check" };
        self.go("import-pin", to);
        Go::Done
    }

    fn pin_again(&mut self, pin: Text) -> Go {
        let another = |w: &mut Web| {
            w.set("import-pin", "", Vec::new());
            w.refuse(Fault::new("WOneIdentity"));
            Go::Done
        };
        let Some(words) = self.hold.words.clone() else { return another(self) };
        match keybox::recover_open(&who::vault(&self.shelf), &words.0) {
            Ok(opened) => Go::Then(Box::new(move |w| match keybox::recover_pin(&who::vault(&w.shelf), &opened, pin.as_str()) {
                Ok(()) => w.pin_set_again(),
                Err(t) => w.failed("import-pin", "", t),
            })),
            Err(t) if t.code == Code::RecoveryNoMatch => another(self),
            Err(t) => self.failed("import-pin", "", t),
        }
    }

    fn pin_set_again(&mut self) -> Go {
        self.shelf.drop_key(crate::quick::KEY);
        Web::save_then(
            |w| w.imported(),
            |w| {
                keybox::lock();
                w.not_stored("import-pin")
            },
        )
    }

    fn act_backup_words(&mut self, name: &str, args: &W) -> bool {
        if name != "RevealWords" || !matches!(self.at("backup-words"), "ask" | "wrong") {
            return false;
        }
        let pin = Text::of(args, "pin");
        self.set("backup-words", "busy", Vec::new());
        self.work(move |w| {
            w.with_pin(pin, false, |w, said| {
                if let Err(t) = said {
                    w.missed("backup-words", "wrong", t);
                    return Go::Done;
                }
                match w.who.as_ref().map(|who| who.words_of(&w.shelf)) {
                    Some(Ok(Some(words))) if w.here == "backup-words" => w.set("backup-words", "", vec![("words", texts(&words.list())), ("left", Value::Null)]),
                    Some(Ok(Some(_))) => w.set("backup-words", "ask", Vec::new()),
                    Some(Err(t)) => return w.failed("backup-words", "ask", t),
                    _ => w.set("backup-words", "none", Vec::new()),
                }
                Go::Done
            })
        });
        true
    }

    fn act_backup_file(&mut self, name: &str, args: &W) -> bool {
        match (name, self.at("backup-file")) {
            ("ExportBackup", "" | "bad-pin" | "short" | "differ" | "blocked") => {
                let (pin, password, again) = (Text::of(args, "pin"), Text::of(args, "password"), Text::of(args, "again"));
                if password.as_str().chars().count() < PASSWORD_MIN {
                    self.set("backup-file", "short", Vec::new());
                } else if password.as_str() != again.as_str() {
                    self.set("backup-file", "differ", Vec::new());
                } else if password.as_str().len() > PASSWORD_MAX {
                    self.set("backup-file", "short", Vec::new());
                    self.refuse(Fault::new("WPasswordLong").args(vec![PASSWORD_MAX.to_string()]));
                } else {
                    self.set("backup-file", "busy", vec![("stage", int(0u64)), ("left", Value::Null)]);
                    self.work(move |w| {
                        w.with_pin(pin, false, move |w, said| {
                            if let Err(t) = said {
                                w.missed("backup-file", "bad-pin", t);
                                return Go::Done;
                            }
                            w.set("backup-file", "busy", vec![("stage", int(1u64))]);
                            Go::Then(Box::new(move |w| w.export(password)))
                        })
                    });
                }
            }
            ("save-again", "saved") => self.work(|w| w.hand_over()),
            ("backup-kept", "saved") => self.work(|w| {
                let shelf = w.shelf.clone();
                let (Some(who), Some(e)) = (w.who.as_mut(), w.hold.exported.as_ref()) else { return Go::Done };
                if let Err(t) = who.backed_up(&shelf, e) {
                    return w.failed("backup-file", "saved", t);
                }
                Web::save_then(
                    |w| {
                        w.hold.exported = None;
                        let to = if w.task.is_some() { w.next() } else { "backup" };
                        w.go("backup-file", to);
                        Go::Done
                    },
                    |w| {
                        w.back();
                        w.refuse(Fault::new("WNotStored").next("WNotStoredNext"));
                        Go::Done
                    },
                )
            }),
            _ => return false,
        }
        true
    }

    fn export(&mut self, password: Text) -> Go {
        let made = match self.who.as_ref() {
            Some(who) => who.sealed(&self.shelf, password.as_str(), self.secs()),
            None => Err(Trouble::new(Code::Locked, "")),
        };
        match made {
            Ok(u) => Go::Then(Box::new(move |w| match u.proved(password.as_str()) {
                Ok(e) => {
                    w.hold.exported = Some(e);
                    w.set("backup-file", "busy", vec![("stage", int(2u64))]);
                    w.hand_over()
                }
                Err(t) => w.failed("backup-file", "", t),
            })),
            Err(t) => self.failed("backup-file", "", t),
        }
    }

    fn hand_over(&mut self) -> Go {
        let Some(e) = self.hold.exported.as_ref() else { return Go::Done };
        let name = format!("{}.{}", backup::file_stem(e.at), backup::EXT);
        Go::Give(
            name,
            e.bytes.clone(),
            Box::new(|w, took| {
                w.set("backup-file", if took { "saved" } else { "blocked" }, Vec::new());
                Go::Done
            }),
        )
    }

    fn act_gate(&mut self, name: &str, args: &W) -> bool {
        if name != "Unlock" || !matches!(self.at("unlock"), "" | "pin" | "wrong" | "missed" | "gone") {
            return self.act_quick_gate(name, args);
        }
        let pin = Text::of(args, "pin");
        self.set("unlock", "busy", Vec::new());
        self.work(move |w| {
            w.with_pin(pin, true, |w, said| {
                if let Err(t) = said.and_then(|()| w.look()) {
                    w.missed("unlock", "wrong", t);
                    return Go::Done;
                }
                w.entered();
                Go::Done
            })
        });
        true
    }

    pub(crate) fn entered(&mut self) {
        let to = self.next();
        self.go("unlock", to);
        self.resume();
    }
}
