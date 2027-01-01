#![allow(dead_code, unused_imports)]

mod node;
mod own;
mod venue;

pub use node::*;
pub use own::*;
pub use venue::*;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use zikaron::json::{parse, Value};
use zikaron_mobile::{Engine, Listener};

pub const PIN: &str = "48261537";
pub const WRONG: &str = "11112222";
pub const WORDS: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

#[derive(Default)]
pub struct Heard {
    pub turned: Mutex<Vec<String>>,
    pub opened: Mutex<Vec<String>>,
    pub handed: Mutex<Vec<String>>,
    pub woke: Mutex<usize>,
}

impl Listener for Heard {
    fn wake(&self) {
        *self.woke.lock().unwrap() += 1;
    }
    fn turned(&self, events: String) {
        self.turned.lock().unwrap().push(events);
    }
    fn open_external(&self, url: String) -> Option<String> {
        self.opened.lock().unwrap().push(url);
        None
    }
    fn install_package(&self, path: String) -> Option<String> {
        self.handed.lock().unwrap().push(path);
        None
    }
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn root(tag: &str) -> PathBuf {
    let r = std::env::temp_dir().join(format!("zm-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&r);
    std::fs::create_dir_all(&r).expect("a folder for the app");
    r
}

pub fn start(r: &std::path::Path, heard: &Arc<Heard>) -> Arc<Engine> {
    let listener: Arc<dyn Listener> = heard.clone();
    Engine::start_at(r.display().to_string(), Some("zh".to_string()), now_ms(), listener).expect("the engine starts")
}

pub fn settle(e: &Engine) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        let wake = e.turn(now_ms()).expect("turn");
        let busy = wake.is_some_and(|w| w <= 100);
        let flying = !matches!(get(&snap(e, "shell"), "flying"), Some(Value::Arr(a)) if a.is_empty());
        if (!busy && !flying) || std::time::Instant::now() >= until {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

pub fn snap(e: &Engine, page: &str) -> Value {
    parse(e.snapshot(page.to_string(), String::new()).expect("snapshot").as_bytes()).expect("snapshot is JSON")
}

pub fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.member(key)
}

pub fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.member(key).and_then(Value::as_str).unwrap_or_default()
}

pub fn act(e: &Engine, json: &str) -> Value {
    let out = e.act(json.to_string()).expect("act");
    parse(out.as_bytes()).expect("act answer is JSON")
}

pub fn ok(v: &Value) -> bool {
    matches!(v.member("ok"), Some(Value::Bool(true)))
}

pub fn set_up(e: &Engine) {
    assert!(ok(&act(e, &format!(r#"{{"do":"SetPin","pin":"{PIN}","again":"{PIN}"}}"#))));
    settle(e);
    assert_eq!(text(&snap(e, "vault"), "vault"), "open");
    assert!(ok(&act(e, &format!(r#"{{"do":"ImportIdentity","words":"{WORDS}","seat":"author","label":"t","network":"custom"}}"#))));
    settle(e);
    assert_eq!(identities(e).len(), 1, "one identity after the import");
}
