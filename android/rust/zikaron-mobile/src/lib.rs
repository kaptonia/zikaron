uniffi::setup_scaffolding!();

pub mod own;

use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};

use app::handset::{self, Hand, Start};
use app::lang::Lang;
use zikaron::json::{canon_bytes, parse, Value};

fn shell_can_cross_threads<T: Send>() {}

const _: fn() = shell_can_cross_threads::<app::shell::Shell>;

const _: fn() = shell_can_cross_threads::<Hand>;

#[derive(Debug, uniffi::Error)]
pub enum MobileError {
    Refused { said: String },
}

impl std::fmt::Display for MobileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MobileError::Refused { said } => f.write_str(said),
        }
    }
}

impl std::error::Error for MobileError {}

fn refused(said: impl Into<String>) -> MobileError {
    MobileError::Refused { said: said.into() }
}

#[uniffi::export(with_foreign)]
pub trait Listener: Send + Sync {
    fn wake(&self);
    fn turned(&self, events: String);
    fn open_external(&self, url: String) -> Option<String>;
    fn install_package(&self, path: String) -> Option<String>;
}

#[derive(uniffi::Record)]
pub struct ZoneYear {
    pub from: i64,
    pub rule: String,
}

type Job = Box<dyn FnOnce(&mut Hand) + Send>;

#[derive(uniffi::Object)]
pub struct Engine {
    jobs: Mutex<Sender<Job>>,
    listener: Arc<dyn Listener>,
    life: Arc<Mutex<Life>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Life {
    Running,
    Closed,
    Died(String),
}

static STARTED: Mutex<Option<Arc<Engine>>> = Mutex::new(None);

fn died_said(why: &str) -> String {
    format!("the engine thread stopped: {why}")
}

fn panic_text(p: &(dyn std::any::Any + Send)) -> String {
    p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_else(|| "panic".to_string())
}

fn tongue_of(lang: &str) -> Result<Lang, MobileError> {
    Lang::ALL.into_iter().find(|l| l.as_str() == lang).ok_or_else(|| refused(format!("lang is zh or en, not {lang}")))
}

fn text(v: &Value) -> String {
    String::from_utf8_lossy(&canon_bytes(v)).into_owned()
}

fn json(s: &str) -> Result<Value, MobileError> {
    parse(s.as_bytes()).map_err(|e| refused(format!("not JSON: {e:?}")))
}

fn host_ports(listener: &Arc<dyn Listener>) {
    let opens = listener.clone();
    app::platform::hosted::set_opener(move |u| match opens.open_external(u.to_string()) {
        None => Ok(()),
        Some(e) => Err(e),
    });
    let installs = listener.clone();
    app::platform::hosted::set_installer(move |path| match installs.install_package(path.to_string()) {
        None => Ok(()),
        Some(e) => Err(e),
    });
}

#[uniffi::export]
impl Engine {
    #[uniffi::constructor]
    pub fn start(root: String, lang: Option<String>, now_ms: u64, listener: Arc<dyn Listener>) -> Result<Arc<Engine>, MobileError> {
        let mut held = STARTED.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(e) = held.as_ref() {
            match e.life() {
                Life::Running => return Ok(e.clone()),
                Life::Died(why) => return Err(refused(died_said(&why))),
                Life::Closed => {}
            }
        }
        let e = Engine::start_at(root, lang, now_ms, listener)?;
        *held = Some(e.clone());
        Ok(e)
    }

    pub fn running(&self) -> Result<(), MobileError> {
        match self.life() {
            Life::Running => Ok(()),
            Life::Closed => Err(refused("the engine is closed")),
            Life::Died(why) => Err(refused(died_said(&why))),
        }
    }

    pub fn turn(&self, now_ms: u64) -> Result<Option<u64>, MobileError> {
        let listener = self.listener.clone();
        self.call(move |h| {
            let t = h.turn(now_ms);
            if t.says() {
                listener.turned(text(&t.out()));
            }
            t.wake_ms
        })
    }

    pub fn touch(&self, now_ms: u64) -> Result<bool, MobileError> {
        self.call(move |h| h.touch(now_ms))
    }

    pub fn act(&self, action: String) -> Result<String, MobileError> {
        let st = json(&action)?;
        self.call(move |h| text(&h.act(&st)))
    }

    pub fn snapshot(&self, page: String, look: String) -> Result<String, MobileError> {
        let look = if look.trim().is_empty() { Value::Obj(Vec::new()) } else { json(&look)? };
        self.call(move |h| h.snapshot(&page, &look).map(|o| text(&o)))?.map_err(refused)
    }

    pub fn check_pin(&self, pin: String) -> Result<(), MobileError> {
        self.call(move |h| h.check_pin(app::secret::Secret::of(&pin)))?.map_err(refused)
    }

    pub fn gate_card(&self, recover: bool, reseal: bool) -> Result<String, MobileError> {
        self.call(move |h| h.gate_card(recover, reseal).to_string())
    }

    pub fn aside_plan(&self) -> Result<String, MobileError> {
        self.call(|h| text(&h.aside_plan()))
    }

    pub fn backup_waiting(&self) -> Result<Option<String>, MobileError> {
        self.call(|h| h.backup_waiting().map(str::to_string))
    }

    pub fn backup_stored(&self, stored: bool) -> Result<(), MobileError> {
        self.call(move |h| h.backup_stored(stored))?.map_err(refused)
    }

    pub fn key_waiting(&self) -> Result<Option<String>, MobileError> {
        self.call(|h| h.key_waiting().map(str::to_string))
    }

    pub fn key_stored(&self, stored: bool) -> Result<(), MobileError> {
        self.call(move |h| h.key_stored(stored))?.map_err(refused)
    }

    pub fn word(&self, lang: String, key: String) -> Result<String, MobileError> {
        let t = tongue_of(&lang)?;
        self.call(move |h| h.word(t, &key))
    }

    pub fn word_misses(&self) -> Result<Vec<String>, MobileError> {
        self.call(|h| h.misses().to_vec())
    }

    pub fn shown_words(&self) -> Result<Vec<String>, MobileError> {
        self.call(|h| h.shown_words())
    }

    pub fn quit(&self) -> Result<bool, MobileError> {
        let life = self.life.clone();
        self.call(move |h| {
            let closed = h.close();
            if closed {
                *life.lock().unwrap_or_else(|e| e.into_inner()) = Life::Closed;
            }
            closed
        })
    }
}

impl Engine {
    pub fn start_at(root: String, lang: Option<String>, now_ms: u64, listener: Arc<dyn Listener>) -> Result<Arc<Engine>, MobileError> {
        let lang = lang.as_deref().map(own::of_system);
        host_ports(&listener);
        let woken = listener.clone();
        let wake: handset::Wake = Arc::new(move || woken.wake());
        let (jobs, inbox) = channel::<Job>();
        let (booted, boot) = channel::<Result<(), String>>();
        let start = Start { root, lang, now_ms };
        let life = Arc::new(Mutex::new(Life::Running));
        let ends = life.clone();
        std::thread::Builder::new()
            .name("zikaron-engine".to_string())
            .spawn(move || {
                let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let mut hand = match handset::boot(&start, wake) {
                        Ok(h) => {
                            let _ = booted.send(Ok(()));
                            h
                        }
                        Err(e) => {
                            let _ = booted.send(Err(e));
                            return;
                        }
                    };
                    while let Ok(job) = inbox.recv() {
                        job(&mut hand);
                        if *ends.lock().unwrap_or_else(|e| e.into_inner()) == Life::Closed {
                            return;
                        }
                    }
                }));
                if let Err(p) = ran {
                    *ends.lock().unwrap_or_else(|e| e.into_inner()) = Life::Died(panic_text(&*p));
                }
            })
            .map_err(|e| refused(e.to_string()))?;
        boot.recv().map_err(|e| refused(e.to_string()))?.map_err(refused)?;
        Ok(Arc::new(Engine { jobs: Mutex::new(jobs), listener, life }))
    }

    fn life(&self) -> Life {
        self.life.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn call<T: Send + 'static>(&self, f: impl FnOnce(&mut Hand) -> T + Send + 'static) -> Result<T, MobileError> {
        let stopped = || match self.life() {
            Life::Died(why) => refused(died_said(&why)),
            _ => refused("the engine has stopped"),
        };
        let (tx, rx) = channel();
        let job: Job = Box::new(move |h| {
            let _ = tx.send(f(h));
        });
        self.jobs.lock().unwrap_or_else(|e| e.into_inner()).send(job).map_err(|_| stopped())?;
        rx.recv().map_err(|_| stopped())
    }
}

#[uniffi::export]
pub fn version() -> String {
    app::about::version().to_string()
}

#[uniffi::export]
pub fn third_party() -> String {
    NOTICES.to_string()
}

const NOTICES: &str = include_str!(concat!(env!("OUT_DIR"), "/third-party-notices.txt"));

#[uniffi::export]
pub fn word_keys() -> Vec<String> {
    handset::words::names()
}

#[uniffi::export]
pub fn word(lang: String, key: String) -> Result<String, MobileError> {
    let t = tongue_of(&lang)?;
    Ok(handset::words::word(t, &key).0)
}

#[uniffi::export]
pub fn qr_modules(text: String) -> Vec<Vec<bool>> {
    handset::words::qr_modules(&text)
}

#[uniffi::export]
pub fn pin_trouble(pin: String) -> Option<String> {
    handset::pin_trouble(&pin).map(str::to_string)
}

#[uniffi::export]
pub fn strangers(cells: Vec<String>) -> Vec<bool> {
    handset::strangers(&cells)
}

#[uniffi::export]
pub fn pages() -> Vec<String> {
    handset::PAGES.iter().map(|p| p.to_string()).collect()
}

#[uniffi::export]
pub fn set_zone_file(tzif: Vec<u8>) -> Result<(), MobileError> {
    zikaron_os::set_zone_rules(zikaron_os::Zone::File(tzif)).map_err(refused)
}

#[uniffi::export]
pub fn set_zone_rule(rule: String) -> Result<(), MobileError> {
    zikaron_os::set_zone_rules(zikaron_os::Zone::Rule(rule)).map_err(refused)
}

#[uniffi::export]
pub fn set_zone_years(years: Vec<ZoneYear>) -> Result<(), MobileError> {
    zikaron_os::set_zone_rules(zikaron_os::Zone::ByYear(years.into_iter().map(|y| (y.from, y.rule)).collect())).map_err(refused)
}

#[uniffi::export]
pub fn set_proxy(host: String, port: u16, exceptions: Vec<String>, pac_url: Option<String>) {
    let place = (!host.is_empty() && port > 0).then(|| zikaron_os::ProxyPlace { scheme: "http".to_string(), host, port, user: None, pass: None });
    zikaron_os::set_system_proxies(zikaron_os::Proxies { https: place.clone(), http: place, socks: None, exceptions, pac_url: pac_url.filter(|u| !u.is_empty()) });
}

#[cfg(test)]
mod tests {
    struct Deaf;

    impl super::Listener for Deaf {
        fn wake(&self) {}
        fn turned(&self, _events: String) {}
        fn open_external(&self, _url: String) -> Option<String> {
            None
        }
        fn install_package(&self, _path: String) -> Option<String> {
            None
        }
    }

    #[test]
    fn starting_again_answers_the_running_engine_and_a_dead_engine_thread_is_said() {
        let r = std::env::temp_dir().join(format!("zm-start-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&r);
        let root = r.display().to_string();
        let start = || super::Engine::start(root.clone(), Some("zh".into()), 1_700_000_000_000, std::sync::Arc::new(Deaf));
        let first = start().expect("starts");
        let again = start().expect("starts again");
        assert!(std::sync::Arc::ptr_eq(&first, &again), "one engine per process: the second start answers the first");
        assert!(first.running().is_ok());
        let _ = first.call(|_| -> () { panic!("boom in a job") });
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while first.running().is_ok() && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let said = first.running().expect_err("the engine thread is gone").to_string();
        assert!(said.contains("stopped") && said.contains("boom in a job"), "{said}");
        let said = first.turn(1_700_000_000_000).expect_err("calls after the death are refused").to_string();
        assert!(said.contains("boom in a job"), "{said}");
        let said = start().err().expect("a dead engine is not restarted behind the host's back").to_string();
        assert!(said.contains("boom in a job"), "{said}");
        let _ = std::fs::remove_dir_all(&r);
    }

    #[test]
    fn the_word_table_is_the_whole_key_list_by_variant_name() {
        let keys = super::word_keys();
        assert_eq!(keys.len(), app::lang::Key::ALL.len());
        assert_eq!(keys.iter().collect::<std::collections::BTreeSet<_>>().len(), keys.len(), "one name per key");
        for k in &keys {
            assert_ne!(super::word("zh".into(), k.clone()).expect("zh"), format!("⟦{k}⟧"));
            assert_ne!(super::word("en".into(), k.clone()).expect("en"), format!("⟦{k}⟧"));
        }
        assert_eq!(super::word("en".into(), "NoSuchWord".into()).expect("en"), "⟦NoSuchWord⟧", "a word not in the table comes back in the placeholder form");
        assert_eq!(super::word("en".into(), "Nothing".into()).expect("en"), app::lang::both(app::lang::Key::Nothing).1);
        assert!(super::word("pt".into(), "PinLockedTitle".into()).is_err());
    }
}
