#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use zikaron::json::{canon_bytes, parse, Value};
use zikaron_mobile::{Engine, Listener};

const EXIT_MISUSE: u8 = 2;
const SCRIPT_BOUND: u64 = 16 * 1024 * 1024;
const BUDGET_MS: u64 = 60_000;
const BUSY_MS: u64 = 100;

#[derive(Default)]
struct Heard {
    turned: Mutex<Vec<String>>,
    opened: Mutex<Vec<String>>,
    handed: Mutex<Vec<String>>,
}

impl Listener for Heard {
    fn wake(&self) {}

    fn turned(&self, events: String) {
        self.turned.lock().unwrap_or_else(|e| e.into_inner()).push(events);
    }

    fn open_external(&self, url: String) -> Option<String> {
        self.opened.lock().unwrap_or_else(|e| e.into_inner()).push(url);
        None
    }

    fn install_package(&self, path: String) -> Option<String> {
        self.handed.lock().unwrap_or_else(|e| e.into_inner()).push(path);
        None
    }
}

struct Run {
    engine: Arc<Engine>,
    home: String,
    room: String,
    kept: String,
    now: u64,
    budget: Duration,
    snaps: Vec<(String, Value)>,
}

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    match args.next().and_then(|a| a.into_string().ok()).as_deref() {
        Some("desk") => {
            app::cli_port::install();
            let a = zikaron_cli::args::Args::read(args.collect());
            zikaron_cli::out::emit(zikaron_cli::verbs::run(&a))
        }
        Some("drive") => match args.map(|a| a.into_string().ok()).collect::<Option<Vec<String>>>().ok_or_else(|| "an argument is not text".to_string()).and_then(|a| drive(&a)) {
            Ok(v) => {
                println!("{}", String::from_utf8_lossy(&canon_bytes(&v)));
                ExitCode::SUCCESS
            }
            Err(e) => misuse(&e),
        },
        _ => misuse("drive --home DIR --script FILE [--lang zh|en] [--budget-ms N] [--now MS], or desk and the command line's own arguments"),
    }
}

fn misuse(said: &str) -> ExitCode {
    eprintln!("zikaron-mobile-drive: {said}");
    ExitCode::from(EXIT_MISUSE)
}

fn drive(args: &[String]) -> Result<Value, String> {
    let (mut home, mut script, mut lang, mut budget, mut now) = (None, None, None, BUDGET_MS, None);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let v = it.next().ok_or_else(|| format!("{flag} needs a value"))?;
        let whole = || v.parse::<u64>().map_err(|_| format!("{flag} is not a whole number: {v}"));
        match flag.as_str() {
            "--home" => home = Some(absolute(v)?),
            "--script" => script = Some(v.clone()),
            "--lang" if v == "zh" || v == "en" => lang = Some(v.clone()),
            "--budget-ms" => budget = whole()?,
            "--now" => now = Some(whole()?),
            _ => return Err(format!("not taken: {flag} {v}")),
        }
    }
    let home = home.ok_or("--home is missing")?;
    let steps = steps_of(Path::new(&script.ok_or("--script is missing")?))?;
    std::fs::create_dir_all(&home).map_err(|e| format!("{home}: {e}"))?;
    let heard = Arc::new(Heard::default());
    let now = now.unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64));
    let engine = Engine::start_at(home.clone(), lang, now, heard.clone()).map_err(|e| e.to_string())?;
    let mut run = Run { engine, home: PathBuf::from(&home).join("home").display().to_string(), room: String::new(), kept: String::new(), now, budget: Duration::from_millis(budget), snaps: Vec::new() };
    let mut done = Vec::new();
    for (name, st) in &steps {
        let mut row = vec![("do".to_string(), Value::Str(name.clone()))];
        match step(&mut run, name, st)? {
            Ok(v) => row.extend([("ok".to_string(), Value::Bool(true)), ("answer".to_string(), v)]),
            Err(e) => row.extend([("ok".to_string(), Value::Bool(false)), ("refused".to_string(), Value::Str(e))]),
        }
        done.push(Value::Obj(row));
    }
    let turned = heard.turned.lock().unwrap_or_else(|e| e.into_inner()).iter().filter_map(|t| parse(t.as_bytes()).ok()).collect();
    let opened = heard.opened.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().map(Value::Str).collect();
    Ok(Value::Obj(vec![
        ("ok".into(), Value::Bool(true)),
        ("steps".into(), Value::Arr(done)),
        ("snaps".into(), Value::Obj(run.snaps)),
        ("turned".into(), Value::Arr(turned)),
        ("opened".into(), Value::Arr(opened)),
        ("handed".into(), Value::Arr(heard.handed.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned().map(Value::Str).collect())),
    ]))
}

fn absolute(p: &str) -> Result<String, String> {
    std::path::absolute(p).map(|p| p.display().to_string()).map_err(|e| format!("{p}: {e}"))
}

fn steps_of(at: &Path) -> Result<Vec<(String, Value)>, String> {
    let said = |e: &dyn std::fmt::Display| format!("{}: {e}", at.display());
    let m = std::fs::metadata(at).map_err(|e| said(&e))?;
    if !m.is_file() || m.len() > SCRIPT_BOUND {
        return Err(said(&"not a script"));
    }
    let v = parse(&std::fs::read(at).map_err(|e| said(&e))?).map_err(|e| said(&format!("not JSON: {e:?}")))?;
    let steps = v.member("steps").and_then(Value::as_arr).ok_or_else(|| said(&"steps is missing or not a list"))?;
    steps.iter().map(|x| x.member("do").and_then(Value::as_str).map(|n| (n.to_string(), x.clone())).ok_or_else(|| said(&"a step has no name"))).collect()
}

fn need(st: &Value, key: &str) -> Result<String, String> {
    st.member(key).and_then(Value::as_str).map(str::to_string).ok_or_else(|| format!("{key} is missing or not text"))
}

fn flag(st: &Value, key: &str) -> Result<bool, String> {
    match st.member(key) {
        Some(Value::Bool(b)) => Ok(*b),
        _ => Err(format!("{key} is missing or not true or false")),
    }
}

impl Run {
    fn placed(&self, x: &str) -> String {
        x.replace("$home", &self.home).replace("$room", &self.room).replace("$kept", &self.kept)
    }

    fn placed_in(&self, v: &Value) -> Value {
        match v {
            Value::Str(x) => Value::Str(self.placed(x)),
            Value::Arr(a) => Value::Arr(a.iter().map(|x| self.placed_in(x)).collect()),
            Value::Obj(m) => Value::Obj(m.iter().map(|(k, x)| (k.clone(), self.placed_in(x))).collect()),
            other => other.clone(),
        }
    }

    fn settle(&self) -> Result<(), String> {
        let until = Instant::now() + self.budget;
        loop {
            let wake = self.engine.turn(self.now).map_err(|e| e.to_string())?;
            if wake.is_none_or(|w| w > BUSY_MS) {
                return Ok(());
            }
            if Instant::now() >= until {
                return Err("still at work when the budget ran out".to_string());
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

type Answer = Result<Value, String>;

fn port(e: &Engine, name: &str, at: &dyn Fn(usize) -> String) -> Result<Answer, String> {
    type Got<T> = Result<T, zikaron_mobile::MobileError>;
    let said = |x: Got<String>| x.map(|x| parse(x.as_bytes()).unwrap_or(Value::Str(x))).map_err(|e| e.to_string());
    let unit = |x: Got<()>| x.map(|()| Value::Null).map_err(|e| e.to_string());
    let on = |x: Got<bool>| x.map(Value::Bool).map_err(|e| e.to_string());
    Ok(match name {
        "scan" => said(e.scan(at(0), at(1))),
        "read-code" => said(e.read_code(at(0))),
        "check-code" => on(e.check_code()),
        "code-of" => said(e.code_of(at(0))),
        "compare" => unit(e.compare(at(0))),
        "compare-side" => unit(e.compare_side(at(0), at(1) == "terms")),
        "let-go" => on(e.let_go(at(0))),
        "set-notes" => unit(e.set_notes(at(0), at(1), at(2))),
        "renew" => said(e.renew(at(0))),
        "what-is" => said(e.what_is(at(0))),
        "address" => said(e.address_cell(at(0))),
        "deleting" => said(e.deleting(at(0))),
        "node-refused" => e.node_refused(at(0).parse().map_err(|_| "a chain is a whole number".to_string())?, at(1)).map(|x| x.map_or(Value::Null, Value::Str)).map_err(|e| e.to_string()),
        "mirror-room" => said(e.mirror_room()),
        "hand-out" => said(e.hand_out()),
        "hand-stored" => unit(e.hand_stored(at(0))),
        "hand-take" => unit(e.hand_take(at(0))),
        "shown-words" => e.shown_words().map(|x| Value::Arr(x.into_iter().map(Value::Str).collect())).map_err(|e| e.to_string()),
        other => return Err(format!("not a port: {other}")),
    })
}

fn step(run: &mut Run, name: &str, st: &Value) -> Result<Answer, String> {
    let text = |x: Result<String, zikaron_mobile::MobileError>| x.map_err(|e| e.to_string());
    let unit = |x: Result<(), zikaron_mobile::MobileError>| x.map(|()| Value::Null).map_err(|e| e.to_string());
    if let Some(n) = st.member("now") {
        run.now = n.as_int().ok_or("now is not a whole number")?;
    }
    Ok(match name {
        "act" => {
            let a = run.placed_in(st.member("action").ok_or("action is missing")?);
            let got = text(run.engine.act(String::from_utf8_lossy(&canon_bytes(&a)).into_owned())).and_then(|x| parse(x.as_bytes()).map_err(|e| format!("{e:?}")));
            got.and_then(|v| run.settle().map(|()| v))
        }
        "turn" => run.engine.turn(run.now).map(|w| w.map_or(Value::Null, Value::Int)).map_err(|e| e.to_string()),
        "touch" => run.engine.touch(run.now).map(Value::Bool).map_err(|e| e.to_string()),
        "snap" => {
            let page = need(st, "page")?;
            let look = st.member("look").map(|l| String::from_utf8_lossy(&canon_bytes(&run.placed_in(l))).into_owned()).unwrap_or_default();
            let first = text(run.engine.snapshot(page.clone(), look.clone()));
            let got = first.and_then(|_| run.settle()).and_then(|()| text(run.engine.snapshot(page.clone(), look))).and_then(|x| parse(x.as_bytes()).map_err(|e| format!("{e:?}")));
            let called = st.member("as").and_then(Value::as_str).unwrap_or(&page).to_string();
            got.map(|v| {
                run.snaps.retain(|(k, _)| *k != called);
                run.snaps.push((called, v));
                Value::Null
            })
        }
        "check-pin" => {
            let pin = need(st, "pin")?;
            unit(run.engine.check_pin(pin)).and_then(|v| run.settle().map(|()| v))
        }
        "backup" => {
            let stored = flag(st, "stored")?;
            unit(run.engine.backup_stored(stored))
        }
        "key" => {
            let stored = flag(st, "stored")?;
            unit(run.engine.key_stored(stored))
        }
        "room" => {
            let kind = need(st, "kind")?;
            text(run.engine.room(kind)).map(|at| {
                run.room = at.clone();
                Value::Str(at)
            })
        }
        "put" => {
            let at = Path::new(&run.room).join(need(st, "name")?);
            let wrote = match st.member("from").and_then(Value::as_str) {
                Some(from) => std::fs::copy(run.placed(from), &at).map(|_| ()),
                None => std::fs::write(&at, need(st, "bytes")?),
            };
            wrote.map(|()| Value::Str(at.display().to_string())).map_err(|e| format!("{}: {e}", at.display()))
        }
        "keep" => {
            let (name, from) = (need(st, "name")?, need(st, "from")?);
            let at = run.placed(&need(st, "path")?);
            let dir = Path::new(&at).is_dir();
            let size = std::fs::metadata(&at).map_or(0, |m| m.len());
            let kept = run.engine.keep_open(name, from, dir, size).and_then(|id| run.engine.keep(id, at).map(|()| Value::Int(id)));
            let kept = kept.map_err(|e| e.to_string()).and_then(|v| run.settle().map(|()| v));
            let sheet = text(run.engine.snapshot("record".to_string(), String::new())).ok().and_then(|x| parse(x.as_bytes()).ok());
            let last = sheet.as_ref().and_then(|v| v.member("shown")?.member("items")?.as_arr()?.last()?.member("at")?.as_str().map(str::to_string));
            run.kept = last.unwrap_or_default();
            kept
        }
        "original" => {
            let content = need(st, "content")?;
            run.engine.original(content, SCRIPT_BOUND).map(|b| Value::Str(zikaron::hexfmt::encode(&zikaron::cryptox::sha256(&b)))).map_err(|e| e.to_string())
        }
        "original-out" => {
            let (content, room) = (need(st, "content")?, run.room.clone());
            text(run.engine.original_out(content, room)).map(Value::Str)
        }
        "keep-end" => unit(run.engine.keep_end()),
        "done" => {
            let path = run.placed(&need(st, "path")?);
            unit(run.engine.done(path))
        }
        "open" => {
            let url = need(st, "url")?;
            unit(run.engine.open_url(url))
        }
        "port" => {
            let name = need(st, "name")?;
            let args = match st.member("args") {
                None => Vec::new(),
                Some(x) => x.as_arr().and_then(|all| all.iter().map(|x| x.as_str().map(|x| run.placed(x))).collect::<Option<Vec<String>>>()).ok_or("args is not a list of text")?,
            };
            let at = |i: usize| args.get(i).cloned().unwrap_or_default();
            let told = port(&run.engine, &name, &at)?;
            let told = told.and_then(|v| run.settle().map(|()| v));
            if name == "hand-out" {
                run.room = told.as_ref().ok().and_then(Value::as_str).and_then(|p| Path::new(p).parent()).map(|p| p.display().to_string()).unwrap_or_default();
            }
            told
        }
        "quit" => run.engine.quit().map(Value::Bool).map_err(|e| e.to_string()),
        other => return Err(format!("not a step: {other}")),
    })
}
