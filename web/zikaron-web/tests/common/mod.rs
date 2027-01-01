#![allow(dead_code)]

pub mod ground;

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};
use zikaron::json::Value;
use zikaron_web::{Turn, Web};
use zikaron_webread::Came;

pub const PIN: &str = "Zk3mQ7xp";
pub const OTHER_PIN: &str = "Ab4nR8yq";
pub const PASSWORD: &str = "backup-pass-1";
pub const WORDS: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";
pub const NOW: u64 = 1_798_709_400;

static ONE: Mutex<()> = Mutex::new(());

pub fn fast() -> MutexGuard<'static, ()> {
    let g = ONE.lock().unwrap_or_else(|e| e.into_inner());
    zikaron_vault::keybox::set_light_kdf(None);
    zikaron_vault::keybox::lock();
    g
}

pub fn random(b: &mut [u8]) -> bool {
    zikaron_os::fill_random(b).is_ok()
}

pub type Node = Box<dyn FnMut(&str, &Value) -> Came>;

pub struct Page {
    pub web: Web,
    pub kept: BTreeMap<String, Vec<u8>>,
    pub given: Vec<(String, Vec<u8>)>,
    pub stores: bool,
    pub takes: bool,
    pub now_ms: u64,
    pub node: Option<Node>,
    pub chain: Option<ground::Ground>,
    pub saves: usize,
    pub asked: Vec<String>,
}

pub fn site() -> String {
    r#"{"chain":{"id":1,"name":"Ethereum","rpc":["https://a.example","https://b.example"]},"logIndex":["https://logs.example/mainnet"],"app":"sample"}"#.to_string()
}

impl Page {
    pub fn on(kept: BTreeMap<String, Vec<u8>>) -> Page {
        Page { web: Web::new(kept.clone(), "0.0.0", random), kept, given: Vec::new(), stores: true, takes: true, now_ms: NOW * 1000, node: None, chain: None, saves: 0, asked: Vec::new() }
    }

    pub fn fresh() -> Page {
        let mut p = Page::on(BTreeMap::new());
        p.start("null", false);
        p
    }

    pub fn start(&mut self, entry: &str, quick: bool) {
        assert!(self.step("Start", &format!(r#"{{"site":{},"entry":{entry},"quick":{quick}}}"#, site())));
    }

    pub fn reload(&mut self) {
        zikaron_vault::keybox::lock();
        self.web = Web::new(self.kept.clone(), "0.0.0", random);
    }

    pub fn step(&mut self, name: &str, args: &str) -> bool {
        let s = self.web.step(name, args.as_bytes(), self.now_ms);
        assert_eq!(s.ok, !s.applied.is_empty());
        s.ok
    }

    pub fn act(&mut self, name: &str, args: &str) {
        assert!(self.step(name, args), "{name} {args}: {:?}", self.here());
        self.settle();
    }

    pub fn open(&mut self, screen: &str) -> String {
        assert!(self.step("Open", &format!(r#"{{"screen":"{screen}","args":{{}}}}"#)), "{screen}");
        self.settle();
        self.state(screen)
    }

    fn answered(&mut self, r: &zikaron_webread::Request) -> Came {
        self.asked.push(match r.method.as_str() {
            "eth_getLogs" => format!("{} {} {}", r.url, r.method, String::from_utf8_lossy(&zikaron::json::canon_bytes(&r.params))),
            other => format!("{} {other}", r.url),
        });
        if let Some(g) = &self.chain {
            g.at(self.now_ms / 1000);
            let node = ["a.example", "b.example", "logs.example"].iter().position(|h| r.url.contains(h)).expect("a host of this site");
            return g.came(node, &r.method, &r.params, r.ticket);
        }
        match self.node.as_mut().map(|n| n(&r.url, &r.params)) {
            Some(Came::Answer { status, body }) if body.starts_with(b"result:") => {
                let v = String::from_utf8_lossy(&body[7..]).into_owned();
                Came::Answer { status, body: format!(r#"{{"jsonrpc":"2.0","id":{},"result":{v}}}"#, r.ticket).into_bytes() }
            }
            Some(other) => other,
            None => Came::Cut("no network in this test".into()),
        }
    }

    pub fn beat(&mut self, t: Turn) -> bool {
        let mut turn = t;
        let mut out: std::collections::VecDeque<zikaron_webread::Request> = Default::default();
        loop {
            out.extend(std::mem::take(&mut turn.ask));
            out.retain(|r| !turn.drop.contains(&r.ticket));
            if let Some(s) = turn.save.take() {
                self.saves += 1;
                if self.stores {
                    for (k, b) in s.changes {
                        match b {
                            Some(b) => self.kept.insert(k, b),
                            None => self.kept.remove(&k),
                        };
                    }
                }
                turn = self.web.saved(s.id, self.stores, self.now_ms);
                continue;
            }
            if let Some(g) = turn.give.take() {
                if self.takes {
                    self.given.push((g.name, g.bytes));
                }
                turn = self.web.given(g.id, self.takes, self.now_ms);
                continue;
            }
            if let Some(r) = out.pop_front() {
                let came = self.answered(&r);
                turn = self.web.answer(r.ticket, came, self.now_ms);
                continue;
            }
            if let Some(w) = turn.wake_ms {
                self.now_ms = self.now_ms.max(w);
            }
            return turn.done;
        }
    }

    pub fn until(&mut self, there: impl Fn(&Page) -> bool) {
        for _ in 0..100_000 {
            if there(self) {
                return;
            }
            let t = self.web.tick(self.now_ms);
            self.beat(t);
        }
        panic!("it never comes: {:?}", self.here());
    }

    pub fn until_noting(&mut self, there: impl Fn(&Page) -> bool, mut note: impl FnMut(&Page)) {
        for _ in 0..100_000 {
            if there(self) {
                return;
            }
            note(self);
            let t = self.web.tick(self.now_ms);
            self.beat(t);
        }
        panic!("it never comes: {:?}", self.here());
    }

    pub fn on_chain(&mut self) -> ground::Ground {
        self.chain.get_or_insert_with(ground::Ground::default).clone()
    }

    pub fn unlock(&mut self) {
        self.open("unlock");
        self.act("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#));
    }

    pub fn whose(&self) -> zikaron_web::who::Who {
        zikaron_web::who::Who::read(&zikaron_web::Shelf::new(self.kept.clone(), random), 1).expect("read").expect("who")
    }

    pub fn settle(&mut self) {
        for _ in 0..10_000 {
            let t = self.web.tick(self.now_ms);
            if self.beat(t) {
                return;
            }
        }
        panic!("it never settles: {:?}", self.here());
    }

    pub fn page(&self, name: &str) -> Value {
        self.web.page(name).unwrap_or(Value::Null)
    }

    pub fn here(&self) -> Vec<Value> {
        ["new-pin", "new-words", "import-pin", "import-check", "unlock", "backup-file", "link-form", "link-account", "link-send", "link-go", "link-done", "fund", "record", "record-send", "record-go", "record-kit", "verify", "verify-grant"].iter().map(|p| self.page(p)).collect()
    }

    pub fn state(&self, page: &str) -> String {
        self.text(page, "state")
    }

    pub fn text(&self, page: &str, field: &str) -> String {
        self.page(page).member(field).and_then(Value::as_str).unwrap_or_default().to_string()
    }

    pub fn int(&self, page: &str, field: &str) -> Option<u64> {
        self.page(page).member(field).and_then(Value::as_int)
    }

    pub fn fault(&self, page: &str) -> String {
        self.page(page).member("fault").and_then(|f| f.member("what")).and_then(Value::as_str).unwrap_or_default().to_string()
    }

    pub fn flag(&self, field: &str) -> bool {
        self.page("zk").member(field) == Some(&Value::Bool(true))
    }

    pub fn words(&self, page: &str) -> Vec<String> {
        self.page(page).member("words").and_then(Value::as_arr).map(|a| a.iter().filter_map(|w| w.as_str().map(str::to_string)).collect()).unwrap_or_default()
    }

    pub fn backup(&self) -> (Option<u64>, u64) {
        let b = self.page("zk").member("backup").cloned().unwrap_or(Value::Null);
        (b.member("at").and_then(Value::as_int), b.member("since").and_then(Value::as_int).unwrap_or(99))
    }

    pub fn pin(&mut self, screen: &str, pin: &str) {
        self.act("pin-first", &format!(r#"{{"pin":"{pin}"}}"#));
        assert_eq!(self.state(screen), format!("{screen}.again"));
        self.act("SetPin", &format!(r#"{{"pin":"{pin}"}}"#));
    }

    pub fn to_the_words(&mut self) -> Vec<String> {
        assert_eq!(self.open("new-pin"), "new-pin");
        self.pin("new-pin", PIN);
        assert_eq!(self.state("new-pin"), "new-words");
        assert_eq!(self.open("new-words"), "new-words.covered");
        self.act("RevealWords", "{}");
        self.words("new-words")
    }

    pub fn confirm(&mut self, words: &[String]) {
        assert_eq!(self.open("new-check"), "new-check");
        let args = words.iter().map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(",");
        self.act("ConfirmIdentity", &format!(r#"{{"words":[{args}]}}"#));
    }

    pub fn made(&mut self) -> Vec<String> {
        let words = self.to_the_words();
        self.confirm(&words);
        assert_eq!(self.state("new-check"), "new-ledger");
        assert_eq!(self.open("new-ledger"), "new-ledger");
        self.act("Genesis", r#"{"statement":"my records"}"#);
        assert_eq!(self.state("new-ledger"), "new-done");
        words
    }

    pub fn backed_up(&mut self) -> Vec<u8> {
        assert_eq!(self.open("backup-file"), "backup-file");
        self.act("ExportBackup", &format!(r#"{{"pin":"{PIN}","password":"{PASSWORD}","again":"{PASSWORD}"}}"#));
        assert_eq!(self.state("backup-file"), "backup-file.saved");
        self.act("backup-kept", "{}");
        self.given.last().expect("a file").1.clone()
    }

    pub fn pick(&mut self, step: &str, name: &str, bytes: Vec<u8>) {
        let id = self.web.file(name, bytes);
        self.act(step, &format!(r#"{{"file":{id}}}"#));
    }

    pub fn import_words(&mut self, words: &str) {
        self.open("import-words");
        let args = words.split(' ').map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(",");
        self.act("ImportIdentity", &format!(r#"{{"words":[{args}]}}"#));
        assert_eq!(self.state("import-words"), "import-pin");
    }
}
