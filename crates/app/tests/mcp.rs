#![cfg(unix)]

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;
use zikaron::json::Value;
use zikaron_glue::door::{Reply, Request};

const BIN: &str = env!("CARGO_BIN_EXE_zikaron");
const EN: &str = "en_US.UTF-8";
const ZH: &str = "zh_CN.UTF-8";

struct Bench {
    root: PathBuf,
    user: PathBuf,
    machine: PathBuf,
    home: PathBuf,
}

impl Bench {
    fn new(tag: &str) -> Bench {
        let base = if std::env::temp_dir().as_os_str().len() <= 40 { std::env::temp_dir() } else { PathBuf::from("/tmp") };
        let root = base.join(format!("zkm-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (user, machine, home) = (root.join("u"), root.join("m"), root.join("h"));
        for d in [&user, &machine, &home] {
            std::fs::create_dir_all(d).expect("dir");
        }
        let machine = std::fs::canonicalize(&machine).expect("machine");
        let home = std::fs::canonicalize(&home).expect("home");
        std::fs::write(user.join(zikaron_os::machine::POINTER), format!("{}\n", machine.display())).expect("pointer");
        Bench { root, user, machine, home }
    }

    fn command(&self, args: &[&str], lang: &str) -> Command {
        let mut c = Command::new(BIN);
        c.args(args)
            .env(zikaron_os::HOME_VAR, &self.user)
            .env_remove("LC_ALL")
            .env_remove("LC_MESSAGES")
            .env_remove("LANGUAGE")
            .env("LANG", lang)
            .env_remove(zikaron_seal::credential::PASS_ENV);
        c
    }

    fn command_with_pass(&self, args: &[&str], lang: &str, pass: &str) -> Command {
        let mut c = self.command(args, lang);
        c.env(zikaron_seal::credential::PASS_ENV, pass);
        c
    }

    fn typed(&self, args: &[&str], lang: &str) -> (i32, Vec<u8>, String) {
        let out = self.command(args, lang).stdin(Stdio::null()).output().expect("runs");
        (out.status.code().unwrap_or(-1), out.stdout, String::from_utf8_lossy(&out.stderr).into_owned())
    }

    fn session(&self, lang: &str) -> Session {
        self.session_with(&["mcp"], lang)
    }

    fn session_with(&self, args: &[&str], lang: &str) -> Session {
        Session::of(self.command(args, lang).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("mcp starts"))
    }
}

impl Session {
    fn of(mut child: std::process::Child) -> Session {
        let out = child.stdout.take().expect("stdout");
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(out).lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        Session { child, lines: rx }
    }
}

impl Bench {
    fn door(&self) -> PathBuf {
        zikaron_glue::door::place(&self.machine, &self.home)
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

struct Session {
    child: std::process::Child,
    lines: mpsc::Receiver<String>,
}

impl Session {
    fn send(&mut self, line: &str) {
        let input = self.child.stdin.as_mut().expect("stdin");
        input.write_all(line.as_bytes()).expect("writes");
        input.write_all(b"\n").expect("writes");
        input.flush().expect("flush");
    }

    fn next(&self, secs: u64) -> Option<(String, Value)> {
        let line = self.lines.recv_timeout(Duration::from_secs(secs)).ok()?;
        let v = zikaron::json::parse_tests_1_3(line.as_bytes()).ok().or_else(|| zikaron::json::parse_tests_1_3(line.replacen("\"code\":-", "\"code\":", 1).as_bytes()).ok())?;
        Some((line, v))
    }

    fn ask(&mut self, line: &str) -> Value {
        self.send(line);
        self.next(60).expect("an answer").1
    }

    fn call(&mut self, id: u64, tool: &str, args: &str) -> Value {
        self.ask(&format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{{"name":"{tool}","arguments":{args}}}}}"#))
    }

    fn end(mut self) -> i32 {
        drop(self.child.stdin.take());
        self.child.wait().expect("ends").code().unwrap_or(-1)
    }
}

fn result(v: &Value) -> &Value {
    v.member("result").unwrap_or_else(|| panic!("no result: {v:?}"))
}

fn text_of(r: &Value) -> String {
    r.member("content").and_then(|c| c.as_arr()).and_then(|c| c.first()).and_then(|c| c.member("text")).and_then(Value::as_str).unwrap_or_default().to_string()
}

fn exit_of(r: &Value) -> Option<u64> {
    r.member("structuredContent").and_then(|s| s.member("exit")).and_then(Value::as_int)
}

fn is_error(r: &Value) -> bool {
    r.member("isError") == Some(&Value::Bool(true))
}

fn desktop(at: &Path, answer: impl Fn(&Request) -> Option<Vec<u8>> + Send + 'static) -> (zikaron_os::door::Closer, mpsc::Receiver<Request>) {
    let (l, closer) = zikaron_os::door::listen(at).expect("the door opens");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        while let Ok(Some(mut s)) = l.accept() {
            let Ok(bytes) = zikaron_glue::door::take(&mut s) else { continue };
            let Some(q) = Request::of_bytes(&bytes) else { continue };
            if let Some(r) = answer(&q) {
                let _ = zikaron_glue::door::put(&mut s, &r);
            }
            let _ = tx.send(q);
        }
    });
    (closer, rx)
}

const INIT: &str = r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#;

#[test]
fn the_handshake_answers_one_of_two_versions() {
    let b = Bench::new("hello");
    for (asked, answered) in [("2025-11-25", "2025-11-25"), ("2025-06-18", "2025-06-18"), ("2024-11-05", "2025-11-25")] {
        let mut s = b.session(EN);
        let v = s.ask(&INIT.replace("2025-06-18", asked));
        let r = result(&v);
        assert_eq!(r.member("protocolVersion").and_then(Value::as_str), Some(answered));
        assert_eq!(zikaron::json::canon_bytes(r.member("capabilities").unwrap()), br#"{"tools":{"listChanged":false}}"#.to_vec());
        assert_eq!(r.member("serverInfo").and_then(|x| x.member("name")).and_then(Value::as_str), Some("zikaron"));
        let small = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../zikaron-os/small-version")).expect("the small number's one place");
        let want = if small.trim() == "0" { env!("CARGO_PKG_VERSION").to_string() } else { format!("{}.{}", env!("CARGO_PKG_VERSION"), small.trim()) };
        assert_eq!(r.member("serverInfo").and_then(|x| x.member("version")).and_then(Value::as_str), Some(want.as_str()), "the program's version, its small number and all");
        assert!(r.member("instructions").and_then(Value::as_str).is_some_and(|x| x.contains("history") && x.contains("anchor")), "the order the tools are used in");
        s.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
        let pong = s.ask(r#"{"jsonrpc":"2.0","id":"p","method":"ping"}"#);
        assert_eq!(pong.member("id").and_then(Value::as_str), Some("p"), "the next line answers the ping: {pong:?}");
        assert_eq!(s.end(), 0, "the input closed, it ends");
    }
}

#[test]
fn the_tools_are_the_verb_tables_and_no_withheld_one_appears() {
    let b = Bench::new("list");
    let mut s = b.session(EN);
    let v = s.ask(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#);
    let tools = result(&v).member("tools").and_then(Value::as_arr).expect("tools").clone();
    let got: Vec<(String, Vec<String>, bool)> = tools
        .iter()
        .map(|t| {
            let name = t.member("name").and_then(Value::as_str).unwrap_or_default().to_string();
            let Some(Value::Obj(props)) = t.member("inputSchema").and_then(|i| i.member("properties")) else { panic!("properties of {name}") };
            let ro = t.member("annotations").and_then(|a| a.member("readOnlyHint")) == Some(&Value::Bool(true));
            let mut ps: Vec<String> = props.iter().map(|(k, _)| k.clone()).collect();
            ps.sort();
            (name, ps, ro)
        })
        .collect();
    let want: Vec<(&str, &[&str], bool)> = vec![
        ("history", &["home", "file", "note", "dir", "repo", "for-app", "for-identity", "for-ref", "for-seat"], false),
        ("grant", &["home", "grantee", "work", "terms", "history", "window-from", "window-to", "scope", "upstream", "supersedes", "exclusive", "terms-file"], false),
        ("revoke", &["home", "grant", "case"], false),
        ("annotate", &["home", "subject", "note"], false),
        ("retract", &["home", "subject", "note"], false),
        ("anchor", &["home"], false),
        ("kit-export", &["home", "entry", "note", "out", "as", "to", "to-key", "originals", "since", "until", "companion", "leave-out"], false),
        ("grant-package", &["home", "grant", "originals", "to", "out"], false),
        ("clean", &["home", "yes"], false),
        ("face-table", &["home"], true),
        ("face-home", &["home", "chain"], false),
        ("face-account", &["home", "platform", "handle", "note"], false),
        ("face-key", &["home", "address", "role", "sig", "note"], false),
        ("face-name", &["home", "name"], false),
        ("face-release", &["home", "subject"], false),
        ("face-reroot", &["home", "to"], false),
        ("face-origin", &["home", "from"], false),
        ("face-joined", &["home", "root", "to"], true),
        ("adopt", &["home", "dir"], false),
        ("mirror-export", &["home", "out"], false),
        ("show", &["ledger", "entry", "path"], true),
        ("audit", &["ledger", "root", "input", "fragment"], true),
        ("scan", &["home"], true),
        ("check-grant", &["ledger", "root", "input", "fragment", "now", "grant", "book", "notices", "endpoint", "log-index"], true),
        ("chain-check", &["ledger", "root", "hop", "now", "input", "fragment", "book", "notices", "endpoint", "log-index"], true),
        ("badge", &["decode"], true),
        ("kit-verify", &["kit", "fragment", "originals-to", "work", "file", "home"], false),
        ("contract", &[], true),
    ];
    let want: Vec<(String, Vec<String>, bool)> = want
        .into_iter()
        .map(|(n, p, ro)| {
            let mut ps: Vec<String> = p.iter().map(|x| x.to_string()).collect();
            ps.sort();
            (n.to_string(), ps, ro)
        })
        .collect();
    let kept: Vec<(String, Vec<String>, bool)> = got.iter().filter(|(n, _, _)| want.iter().any(|(w, _, _)| w == n)).cloned().collect();
    assert_eq!(kept, want, "the tools offered before keep their parameters and their reading");
    for (name, _, _) in &got {
        assert!(zikaron_cli::verbs::VERBS.contains(&name.as_str()), "{name} is a verb");
    }
    let mut names: Vec<&str> = got.iter().map(|(n, _, _)| n.as_str()).collect();
    names.sort_unstable();
    let mut every: Vec<&str> = zikaron_cli::verbs::VERBS.iter().copied().filter(|v| !["keygen", "mcp", zikaron_cli::verbs_own::BUILD].contains(v) && !zikaron_cli::verbs_own::at_desk(v)).collect();
    every.sort_unstable();
    assert_eq!(names, every, "every verb the credential can do is a tool");
    for (name, ro) in [("hand-over", false), ("take-over", false), ("key-export", false), ("vault-backup", false), ("vault-status", true), ("chain-list", true), ("chain-add", false), ("face-consent", true), ("ledger-fetch", false), ("home-move", false)] {
        assert_eq!(got.iter().find(|(n, _, _)| n == name).map(|(_, _, r)| *r), Some(ro), "{name}");
    }
    assert_eq!(got.iter().find(|(n, _, _)| n == "migrate").map(|(_, _, r)| *r), Some(false), "migrate, out of the hand list, is a tool that writes");
    for withheld in ["keygen", "init", "key-words", "key-primary", "vault-reseal", "mcp", "vault-init", "depth"] {
        assert!(!got.iter().any(|(n, _, _)| n == withheld), "{withheld} is withheld");
        let e = s.call(9, withheld, "{}");
        assert!(e.member("error").is_some(), "{withheld}: {e:?}");
    }
    let anchor = tools.iter().find(|t| t.member("name").and_then(Value::as_str) == Some("anchor")).expect("anchor");
    let notes = anchor.member("annotations").expect("annotations");
    assert_eq!((notes.member("destructiveHint"), notes.member("openWorldHint")), (Some(&Value::Bool(true)), Some(&Value::Bool(true))));
    let schema = |name: &str, k: &str| tools.iter().find(|t| t.member("name").and_then(Value::as_str) == Some(name)).and_then(|t| t.member("inputSchema")).and_then(|i| i.member(k)).cloned();
    let names = |xs: &[&str]| Some(Value::Arr(xs.iter().map(|x| Value::Str(x.to_string())).collect()));
    let branches = |xs: &[&str]| {
        Some(Value::Arr(xs.iter().map(|x| Value::Obj(vec![("required".to_string(), Value::Arr(vec![Value::Str(x.to_string())]))])).collect()))
    };
    assert_eq!(schema("kit-export", "required"), names(&["home", "out"]));
    assert_eq!(schema("grant-package", "required"), names(&["home", "out", "grant"]));
    assert_eq!((schema("grant", "required"), schema("grant", "anyOf")), (names(&["home", "grantee", "work"]), branches(&["terms", "terms-file"])));
    assert_eq!(schema("annotate", "required"), names(&["home", "note"]));
    assert_eq!(schema("retract", "required"), names(&["home", "subject"]));
    assert_eq!((schema("history", "required"), schema("history", "oneOf")), (names(&["home"]), branches(&["file", "dir", "repo"])));
    assert_eq!(schema("diligence", "required"), names(&["home", "address"]));
    assert_eq!(schema("adopt", "required"), names(&["home", "dir"]));
    assert_eq!(schema("mirror-export", "required"), names(&["home", "out"]));
    assert_eq!(schema("kit-verify", "required"), names(&["kit"]));
    assert_eq!(schema("check-grant", "required"), names(&["grant"]));
    assert_eq!(schema("scan", "required"), names(&["home"]));
    assert_eq!(schema("badge", "required"), names(&["decode"]));
    assert_eq!((schema("audit", "required"), schema("audit", "anyOf")), (None, branches(&["ledger", "input"])));
    assert_eq!((schema("show", "required"), schema("show", "oneOf")), (None, branches(&["path", "entry"])));
    assert_eq!((schema("chain-check", "required"), schema("contract", "required")), (names(&["hop"]), None));
    let kit = tools.iter().find(|t| t.member("name").and_then(Value::as_str) == Some("kit-export")).expect("kit-export");
    let entry = kit.member("inputSchema").and_then(|i| i.member("properties")).and_then(|p| p.member("entry")).expect("entry");
    assert_eq!(entry.member("type").and_then(Value::as_str), Some("array"));
}

#[test]
fn a_write_through_the_desktop_answers_as_the_terminal() {
    let b = Bench::new("door");
    let home = b.home.display().to_string();
    let wrote = Reply::Wrote { entry_id: "0xe".into(), ledger: "/l".into(), seq: 3 }.to_bytes();
    let (closer, rx) = desktop(&b.door(), move |_| Some(wrote.clone()));
    let (code, out, _) = b.typed(&["annotate", "--home", &home, "--subject", "s", "--note", "注记"], EN);
    let typed = rx.recv_timeout(Duration::from_secs(30)).expect("asked by the terminal");
    let mut s = b.session(EN);
    let r = s.call(1, "annotate", &format!(r#"{{"home":"{home}","subject":"s","note":"注记"}}"#));
    let asked = rx.recv_timeout(Duration::from_secs(30)).expect("asked through mcp");
    closer.close();
    let r = result(&r);
    assert_eq!(text_of(r).as_bytes(), out.as_slice(), "byte for byte");
    assert_eq!(exit_of(r), Some(code as u64));
    assert!(!is_error(r));
    assert_eq!((asked.verb, asked.args), (typed.verb, typed.args), "the desktop is asked the same");
    s.end();
}

#[test]
fn the_way_is_judged_at_each_call_and_answered_as_the_terminal() {
    let b = Bench::new("ways");
    let home = b.home.display().to_string();
    let mut s = b.session(ZH);
    let (code, out, _) = b.typed(&["retract", "--home", &home, "--subject", "s"], ZH);
    let r = s.call(1, "retract", &format!(r#"{{"home":"{home}","subject":"s"}}"#));
    let r = result(&r);
    assert_eq!((text_of(r).into_bytes(), exit_of(r)), (out, Some(code as u64)), "both closed: as typed");
    assert_eq!(code, 4);
    let issue = || zikaron_seal::credential::issue(&b.machine, "acct", zikaron_seal::credential::Term { issued: 10, expires: Some(70) }).expect("issued");
    issue();
    std::fs::create_dir_all(zikaron_seal::envelope::label_path(&b.home).parent().unwrap()).expect("settings");
    std::fs::write(zikaron_seal::envelope::label_path(&b.home), b"{}").expect("a label: a home kept sealed");
    let r = s.call(2, "retract", &format!(r#"{{"home":"{home}","subject":"s"}}"#));
    let r = result(&r);
    issue();
    let ledger = b.home.join("ledger").display().to_string();
    let (code, out, _) = b.typed(&["retract", "--ledger", &ledger, "--subject", "s"], ZH);
    assert_eq!((text_of(r).into_bytes(), exit_of(r)), (out.clone(), Some(code as u64)), "with the credential: as typed");
    assert_ne!(code, 2, "an answer, not misuse: {}", String::from_utf8_lossy(&out));
    assert!(!is_error(r));
    s.end();
}

#[test]
fn a_program_key_reaches_each_call_through_the_environment() {
    let b = Bench::new("pass");
    zikaron_seal::credential::issue(&b.machine, "acct", zikaron_seal::credential::Term { issued: 10, expires: None }).expect("issued");
    std::fs::create_dir_all(zikaron_seal::envelope::label_path(&b.home).parent().unwrap()).expect("settings");
    std::fs::write(zikaron_seal::envelope::label_path(&b.home), b"{}").expect("a label: a home kept sealed");
    let home = b.home.display().to_string();
    let ledger = b.home.join("ledger").display().to_string();
    let call = format!(r#"{{"home":"{home}","subject":"s"}}"#);
    let typed = ["retract", "--ledger", ledger.as_str(), "--subject", "s"];
    let pass = format!("zkp_{}", "ab".repeat(32));
    let mut s = b.session(EN);
    let r = s.call(1, "retract", &call);
    let r = result(&r);
    let out = b.command(&typed, EN).stdin(Stdio::null()).output().expect("runs");
    assert_eq!((text_of(r).into_bytes(), exit_of(r)), (out.stdout.clone(), Some(1)), "as typed");
    assert!(String::from_utf8_lossy(&out.stdout).contains("E_CREDENTIAL_PASS_MISSING"));
    s.end();
    let child = b.command_with_pass(&["mcp"], EN, &pass).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("mcp starts");
    let mut s = Session::of(child);
    for id in [2, 3] {
        let r = s.call(id, "retract", &call);
        let r = result(&r);
        let out = b.command_with_pass(&typed, EN, &pass).stdin(Stdio::null()).output().expect("runs");
        assert_eq!((text_of(r).into_bytes(), exit_of(r)), (out.stdout.clone(), Some(1)), "as typed with the key");
        let said = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(said.contains("E_CREDENTIAL_PASS_UNKNOWN") && !said.contains(&pass[4..]), "{said}");
    }
    s.end();
}

#[test]
fn misuse_and_what_is_refused_by_name() {
    let b = Bench::new("misuse");
    let (closer, rx) = desktop(&b.door(), |_| Some(Reply::Closed.to_bytes()));
    let home = b.home.display().to_string();
    let mut s = b.session(EN);
    let r = s.call(1, "kit-export", &format!(r#"{{"home":"{home}"}}"#));
    let r = result(&r);
    let (_, _, err) = b.typed(&["kit-export", "--home", &home], EN);
    assert!(is_error(r));
    assert_eq!((exit_of(r), text_of(r)), (Some(2), err.trim_end().to_string()));
    for (args, first) in [
        (r#"{"home":"rel/h","subject":"s"}"#.to_string(), "E_ARGS --home"),
        (format!(r#"{{"home":"{home}","nope":"x"}}"#), "E_ARGS #2 (4 bytes)"),
        (format!(r#"{{"home":"{home}","subject":["s"]}}"#), "E_ARGS --subject"),
        (r#"{"subject":"s"}"#.to_string(), "E_ARGS --home"),
    ] {
        let r = s.call(2, "annotate", &args);
        let r = result(&r);
        assert!(is_error(r), "{args}");
        assert_eq!(text_of(r).lines().next(), Some(first), "{args}");
    }
    let r = s.call(5, "kit-verify", &format!(r#"{{"kit":"{home}","originals-to":"rel/out"}}"#));
    let r = result(&r);
    assert!(is_error(r));
    assert_eq!(text_of(r).lines().next(), Some("E_ARGS --originals-to"));
    let r = s.call(6, "kit-verify", &format!(r#"{{"home":"{home}","kit":"{home}","fragment":"{home}"}}"#));
    let r = result(&r);
    assert!(is_error(r));
    assert_eq!(text_of(r).lines().next(), Some("E_ARGS --fragment"));
    let r = s.call(7, "kit-export", &format!(r#"{{"home":"{home}","out":"{home}/o.zkit","to":"0x{}","to-key":"0x02{}"}}"#, "11".repeat(20), "11".repeat(32)));
    let r = result(&r);
    assert!(is_error(r));
    assert_eq!((exit_of(r), text_of(r).lines().next()), (Some(2), Some("E_ARGS --to --to-key")));
    for (n, at) in [("-1", "params.arguments.n"), ("1.5", "params.arguments.n"), ("9007199254740992", "params.arguments.n")] {
        s.send(&format!(r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"annotate","arguments":{{"n":{n}}}}}}}"#));
        let (line, v) = s.next(30).expect("answered");
        assert!(line.contains("\"code\":-32600"), "{line}");
        assert_eq!(v.member("error").and_then(|e| e.member("data")).and_then(|d| d.member("at")).and_then(Value::as_str), Some(at), "{n}");
    }
    let (line, _) = {
        s.send(r#"{"jsonrpc":"2.0","id":4,"method":"resources/list"}"#);
        s.next(30).expect("answered")
    };
    assert!(line.contains("\"code\":-32601"), "{line}");
    s.end();
    closer.close();
    let asked: Vec<Request> = rx.try_iter().collect();
    assert_eq!(asked.len(), 0, "misuse and mcp's own refusals ask no desktop");
}

#[test]
fn closed_and_cancellations_are_said_as_they_are() {
    let b = Bench::new("cancel");
    let home = b.home.display().to_string();
    let (came_tx, came) = mpsc::channel::<()>();
    let (go, gate) = mpsc::channel::<()>();
    let (came_tx, gate) = (std::sync::Mutex::new(came_tx), std::sync::Mutex::new(gate));
    let (closer, rx) = desktop(&b.door(), move |q| {
        if q.verb == "history" {
            let _ = came_tx.lock().unwrap().send(());
            let _ = gate.lock().unwrap().recv_timeout(Duration::from_secs(30));
            return Some(Reply::Wrote { entry_id: "0xe".into(), ledger: "/l".into(), seq: 1 }.to_bytes());
        }
        Some(Reply::Closed.to_bytes())
    });
    let mut s = b.session(EN);
    let r = s.call(1, "annotate", &format!(r#"{{"home":"{home}","subject":"s"}}"#));
    let r = result(&r);
    assert!(!is_error(r));
    assert_eq!(exit_of(r), Some(4));
    assert!(text_of(r).contains("CLOSED"), "{}", text_of(r));
    let file = b.root.join("f.txt");
    std::fs::write(&file, b"x").expect("file");
    s.send(&format!(r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"history","arguments":{{"home":"{home}","file":"{}"}}}}}}"#, file.display()));
    came.recv_timeout(Duration::from_secs(30)).expect("the write reached the desktop");
    s.send(r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":2}}"#);
    s.send(r#"{"jsonrpc":"2.0","id":9,"method":"ping"}"#);
    let (_, v) = s.next(30).expect("the ping is answered");
    assert_eq!(v.member("id"), Some(&Value::Int(9)), "the cancel was read while the write was still at the desktop: {v:?}");
    let _ = go.send(());
    let (_, v) = s.next(30).expect("the write is answered");
    assert_eq!(v.member("id"), Some(&Value::Int(2)));
    assert_eq!(exit_of(result(&v)), Some(0));
    let pipe = b.root.join("pipe");
    assert!(Command::new("mkfifo").arg(&pipe).status().expect("mkfifo").success());
    s.send(&format!(r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"show","arguments":{{"path":"{}"}}}}}}"#, pipe.display()));
    std::thread::sleep(Duration::from_millis(500));
    s.send(r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":3}}"#);
    let after = s.call(4, "contract", "{}");
    assert_eq!(after.member("id"), Some(&Value::Int(4)), "the cancelled read is not answered: {after:?}");
    s.end();
    closer.close();
    let _ = rx.try_iter().count();
}

#[test]
fn calls_piped_in_before_the_input_closes_are_each_done_and_answered() {
    let b = Bench::new("piped");
    let mut c = b.command(&["mcp"], EN);
    let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("mcp starts");
    let mut input = child.stdin.take().expect("stdin");
    for line in [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"contract","arguments":{}}}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"contract","arguments":{}}}"#,
    ] {
        input.write_all(line.as_bytes()).expect("writes");
        input.write_all(b"\n").expect("writes");
    }
    drop(input);
    let out = child.wait_with_output().expect("ends");
    let ids: Vec<Value> = String::from_utf8_lossy(&out.stdout).lines().filter_map(|l| zikaron::json::parse_tests_1_3(l.as_bytes()).ok()).filter_map(|v| v.member("id").cloned()).collect();
    assert_eq!(ids, [Value::Int(1), Value::Int(2), Value::Int(3)], "every call in the queue is answered before the server ends; victim: a script that pipes its requests and closes, told nothing of calls never done");
}

#[test]
fn each_read_tool_answers_as_the_terminal() {
    let b = Bench::new("reads");
    let none = b.root.join("none.json").display().to_string();
    let ledger = b.home.join("ledger").display().to_string();
    let cases: Vec<(&str, String, Vec<String>)> = vec![
        ("contract", "{}".into(), vec![]),
        ("show", format!(r#"{{"path":"{none}"}}"#), vec!["--path".into(), none.clone()]),
        ("audit", format!(r#"{{"ledger":"{ledger}"}}"#), vec!["--ledger".into(), ledger.clone()]),
        ("check-grant", format!(r#"{{"grant":"{none}"}}"#), vec!["--grant".into(), none.clone()]),
        ("chain-check", "{}".into(), vec![]),
        ("badge", format!(r#"{{"decode":"{none}"}}"#), vec!["--decode".into(), none.clone()]),
        ("kit-verify", format!(r#"{{"kit":"{none}"}}"#), vec!["--kit".into(), none.clone()]),
    ];
    let mut s = b.session(EN);
    for (i, (tool, args, flags)) in cases.into_iter().enumerate() {
        let mut typed: Vec<&str> = vec![tool];
        typed.extend(flags.iter().map(String::as_str));
        let (code, out, err) = b.typed(&typed, EN);
        let r = s.call(i as u64 + 1, tool, &args);
        let r = result(&r);
        let text = if code == 2 { err.trim_end().to_string() } else { String::from_utf8_lossy(&out).into_owned() };
        assert_eq!((text_of(r), exit_of(r)), (text, Some(code as u64)), "{tool}");
        assert_eq!(is_error(r), code == 2, "{tool}");
    }
    s.end();
}

#[test]
fn mcp_given_a_flag_is_misuse() {
    let b = Bench::new("flag");
    let (code, out, err) = b.typed(&["mcp", "--home", "/x"], EN);
    assert_eq!((code, out.len()), (2, 0), "{err}");
}

#[test]
fn the_module_listens_on_nothing_writes_nothing_and_opens_no_key() {
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../zikaron-cli/src/mcp.rs")).expect("source");
    let code: String = src.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
    for w in ["Listener", "bind(", "fs::write", "File::create", "OpenOptions", "keybox", "credential::open", "sealed::", "envelope::open", "read_label", "stdout()", "println!", "print!", "PASS_ENV", "ZIKARON_CLI_PASS", "env_clear", "env_remove"] {
        assert!(!code.contains(w), "mcp.rs has {w}");
    }
    assert!(code.contains("crate::desk::writes_alone"), "the way is judged by the one judgement");
}

#[test]
fn messages_are_refused_by_what_and_where() {
    let b = Bench::new("refused");
    let mut s = b.session(EN);
    let line = |s: &mut Session, m: &str| {
        s.send(m);
        s.next(30).expect("answered").0
    };
    assert!(line(&mut s, "{not json").contains("\"code\":-32700"));
    let deep = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"ping","params":{}{}}}"#, "[".repeat(130), "]".repeat(130));
    let l = line(&mut s, &deep);
    assert!(l.contains("\"code\":-32600") && l.contains("E_DEPTH"), "{l}");
    let l = line(&mut s, r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"show","arguments":{"path":"/a","path":"/b"}}}"#);
    assert!(l.contains("\"at\":\"params.arguments.path\""), "{l}");
    for n in ["+1", ".5", "-1"] {
        let l = line(&mut s, &format!(r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"show","arguments":{{"n":{n}}}}}}}"#));
        assert!(l.contains("\"code\":-32600") && l.contains("\"at\":\"params.arguments.n\""), "{n}: {l}");
    }
    let l = line(&mut s, r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"keygen"}}"#);
    assert!(l.contains("\"code\":-32602"), "{l}");
    s.send(r#"{"jsonrpc":"2.0","id":99,"result":{}}"#);
    let l = line(&mut s, r#"{"jsonrpc":"2.0","id":"p","method":"ping"}"#);
    assert!(l.contains("\"id\":\"p\""), "{l}");
    assert_eq!(s.end(), 0);
}

#[test]
fn parameters_are_laid_out_as_the_table_says() {
    let b = Bench::new("params");
    let home = b.home.display().to_string();
    let (closer, rx) = desktop(&b.door(), |_| Some(Reply::Kit { kit_id: "k".into(), path: "/o".into(), entries: 2, files: 0, dropped: vec![], originals: vec![], left_out: vec![], companion: None }.to_bytes()));
    let mut s = b.session(EN);
    let r = s.call(1, "chain-check", r#"{"hop":["/a.grant=rel/input.json"]}"#);
    assert_eq!(text_of(result(&r)).lines().next(), Some("E_ARGS --hop"));
    let (one, two) = ("ab".repeat(32), "cd".repeat(32));
    let r = s.call(2, "kit-export", &format!(r#"{{"home":"{home}","out":"/o","entry":["{one}","{two}"]}}"#));
    assert_eq!(exit_of(result(&r)), Some(0), "{r:?}");
    let q = rx.recv_timeout(Duration::from_secs(30)).expect("asked");
    let entries: Vec<&str> = q.args.iter().filter(|(k, _)| k == "entry").map(|(_, v)| v.as_str()).collect();
    assert_eq!(entries, vec![format!("0x{one}").as_str(), format!("0x{two}").as_str()], "once per value, in order");
    let r = s.call(3, "annotate", &format!(r#"{{"home":"{home}","note":"a\u0000b"}}"#));
    assert_eq!(text_of(result(&r)).lines().next(), Some("E_ARGS --note"));
    let g = "0x0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";
    let r = s.call(4, "kit-export", &format!(r#"{{"home":"{home}","out":"/o2","to-key":"{g}"}}"#));
    assert_eq!(exit_of(result(&r)), Some(0), "{r:?}");
    let q = rx.recv_timeout(Duration::from_secs(30)).expect("asked");
    assert!(q.args.iter().any(|(k, v)| k == "to-key" && v == g), "{:?}", q.args);
    let _ = s.call(5, "kit-verify", &format!(r#"{{"home":"{home}","kit":"/k.zkit","originals-to":"/out"}}"#));
    let q = rx.recv_timeout(Duration::from_secs(30)).expect("asked");
    assert_eq!((q.verb.as_str(), q.args.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>()), ("kit-verify", vec!["kit", "originals-to"]));
    s.end();
    closer.close();
}

#[test]
fn a_call_queued_when_the_input_closes_is_done_and_a_cancelled_one_is_not() {
    let b = Bench::new("notyet");
    let home = b.home.display().to_string();
    let (came_tx, came) = mpsc::channel::<()>();
    let (go, gate) = mpsc::channel::<()>();
    let (came_tx, gate) = (std::sync::Mutex::new(came_tx), std::sync::Mutex::new(gate));
    let (closer, rx) = desktop(&b.door(), move |_| {
        let _ = came_tx.lock().unwrap().send(());
        let _ = gate.lock().unwrap().recv_timeout(Duration::from_secs(30));
        Some(Reply::Wrote { entry_id: "0xe".into(), ledger: "/l".into(), seq: 1 }.to_bytes())
    });
    let mut s = b.session(EN);
    let file = b.root.join("f.txt");
    std::fs::write(&file, b"x").expect("file");
    s.send(&format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"history","arguments":{{"home":"{home}","file":"{}"}}}}}}"#, file.display()));
    came.recv_timeout(Duration::from_secs(30)).expect("the first call reached the desktop");
    s.send(&format!(r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"annotate","arguments":{{"home":"{home}","note":"cancelled"}}}}}}"#));
    s.send(r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":2}}"#);
    s.send(&format!(r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"annotate","arguments":{{"home":"{home}","note":"after the input closes"}}}}}}"#));
    s.send(r#"{"jsonrpc":"2.0","id":9,"method":"ping"}"#);
    let (_, v) = s.next(30).expect("the ping is answered");
    assert_eq!(v.member("id"), Some(&Value::Int(9)), "the lines before it were read while the first call was still at the desktop: {v:?}");
    let lines: Vec<String> = {
        drop(s.child.stdin.take());
        std::thread::sleep(Duration::from_secs(1));
        let _ = go.send(());
        let _ = go.send(());
        let mut got = Vec::new();
        while let Some((l, _)) = s.next(30) {
            got.push(l);
        }
        got
    };
    assert_eq!(s.child.wait().expect("ends").code(), Some(0));
    closer.close();
    let asked: Vec<Request> = rx.try_iter().collect();
    assert_eq!(asked.iter().map(|q| q.verb.as_str()).collect::<Vec<_>>(), ["history", "annotate"], "the call queued when the input closed reached the desktop, the cancelled one did not; victim: a script that pipes its requests and closes");
    assert!(asked[1].args.iter().any(|(_, v)| v == "after the input closes"), "the queued one, not the cancelled one: {:?}", asked[1].args);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].contains("\"id\":1") && lines[1].contains("\"id\":3"), "{lines:?}");
}

#[test]
fn a_write_tool_goes_with_the_key_the_server_was_started_with() {
    let b = Bench::new("keyroad");
    let ledger = b.root.join("plain");
    let key = b.root.join("key");
    let (code, out, _) = b.typed(&["keygen"], EN);
    assert_eq!(code, 0);
    let made = zikaron::json::parse_tests_1_3(&out).expect("keygen answers");
    let privkey = made.member("privkey").and_then(Value::as_str).expect("a key").to_string();
    let mut o = zikaron_os::Options::new();
    o.write(true).create_new(true);
    zikaron_os::owner_only(&mut o).open(&key).expect("the key file").write_all(format!("{privkey}\n").as_bytes()).expect("its bytes");
    let (ledger_s, key_s) = (ledger.display().to_string(), key.display().to_string());
    assert_eq!(b.typed(&["init", "--ledger", &ledger_s, "--key-file", &key_s, "--statement", "a plain ledger"], EN).0, 0, "a plain ledger");
    let mut s = b.session_with(&["mcp", "--key-file", &key_s, "--endpoint", "11155111=http://127.0.0.1:9"], EN);
    let list = s.ask(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#);
    let listed = String::from_utf8(zikaron::json::canon_bytes(&list)).expect("text");
    let params: Vec<String> = list.member("result").and_then(|r| r.member("tools")).and_then(Value::as_arr).map(|t| t.iter().filter_map(|x| x.member("inputSchema").and_then(|i| i.member("properties"))).flat_map(|p| match p { Value::Obj(m) => m.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>(), _ => Vec::new() }).collect()).unwrap_or_default();
    assert!(!params.iter().any(|p| p == "key-file" || p == "key") && !listed.contains(&key_s), "the key file is no tool's parameter");
    let r = s.call(2, "annotate", &format!(r#"{{"home":"{ledger_s}","note":"by the key road"}}"#));
    let r = result(&r);
    assert_eq!(exit_of(r), Some(0), "written with the key: {}", text_of(r));
    assert!(!text_of(r).contains(&key_s), "no answer carries the key file's path");
    let (typed_code, typed_out, _) = b.typed(&["annotate", "--ledger", &ledger_s, "--key-file", &key_s, "--note", "typed"], EN);
    assert_eq!(typed_code, 0);
    let entries = std::fs::read_dir(&ledger).expect("the ledger").count();
    assert!(entries >= 3, "genesis and two notes: {entries}");
    assert!(String::from_utf8_lossy(&typed_out).contains("\"seq\":2"), "the tool's write came first (seq 1)");
    assert_eq!(s.end(), 0);
    let (code, out, err) = b.typed(&["mcp", "--endpoint", "11155111=http://127.0.0.1:9"], EN);
    assert_eq!((code, out.is_empty()), (2, true));
    assert!(err.lines().next().unwrap_or_default().contains("--key-file"), "{err}");
}

#[test]
fn anchor_goes_with_the_key_the_server_was_started_with() {
    let b = Bench::new("keyroad-anchor");
    let ledger = b.root.join("plain");
    let key = b.root.join("key");
    let (code, out, _) = b.typed(&["keygen"], EN);
    assert_eq!(code, 0);
    let made = zikaron::json::parse_tests_1_3(&out).expect("keygen answers");
    let privkey = made.member("privkey").and_then(Value::as_str).expect("a key").to_string();
    let mut o = zikaron_os::Options::new();
    o.write(true).create_new(true);
    zikaron_os::owner_only(&mut o).open(&key).expect("the key file").write_all(format!("{privkey}\n").as_bytes()).expect("its bytes");
    let (ledger_s, key_s) = (ledger.display().to_string(), key.display().to_string());
    assert_eq!(b.typed(&["init", "--ledger", &ledger_s, "--key-file", &key_s, "--statement", "a plain ledger"], EN).0, 0, "a plain ledger");
    let node = "11155111=http://127.0.0.1:9";
    let mut s = b.session_with(&["mcp", "--key-file", &key_s, "--endpoint", node, "--proxy", "none"], EN);
    let r = s.call(2, "anchor", &format!(r#"{{"home":"{ledger_s}"}}"#));
    let r = result(&r);
    let (typed_code, typed_out, _) = b.typed(&["anchor", "--ledger", &ledger_s, "--key-file", &key_s, "--endpoint", node, "--proxy", "none"], EN);
    assert_eq!(typed_code, 4, "{}", String::from_utf8_lossy(&typed_out));
    assert_eq!(exit_of(r), Some(4), "the key road's answer: {}", text_of(r));
    assert_eq!(text_of(r).trim_end(), String::from_utf8_lossy(&typed_out).trim_end(), "answered as typed");
    assert!(!text_of(r).contains("E_DESKTOP") && !text_of(r).contains(&key_s), "{}", text_of(r));
    assert_eq!(s.end(), 0);
}

#[test]
fn the_key_road_leaves_the_tools_that_write_no_entry_as_they_are() {
    let b = Bench::new("keyroad-others");
    let key = b.root.join("key");
    let (code, out, _) = b.typed(&["keygen"], EN);
    assert_eq!(code, 0);
    let made = zikaron::json::parse_tests_1_3(&out).expect("keygen answers");
    let privkey = made.member("privkey").and_then(Value::as_str).expect("a key").to_string();
    let mut o = zikaron_os::Options::new();
    o.write(true).create_new(true);
    zikaron_os::owner_only(&mut o).open(&key).expect("the key file").write_all(format!("{privkey}\n").as_bytes()).expect("its bytes");
    let home = b.root.join("desk-home");
    std::fs::create_dir_all(&home).expect("a data folder");
    let kit = b.root.join("a.zkit");
    std::fs::write(&kit, b"zikaron-kit-file/1\n").expect("a package file");
    let (home_s, key_s, kit_s, out_s) = (home.display().to_string(), key.display().to_string(), kit.display().to_string(), b.root.join("out.zkit").display().to_string());
    let calls = [
        ("kit-export", format!(r#"{{"home":"{home_s}","out":"{out_s}"}}"#)),
        ("kit-verify", format!(r#"{{"home":"{home_s}","kit":"{kit_s}"}}"#)),
        ("clean", format!(r#"{{"home":"{home_s}"}}"#)),
    ];
    let answers = |argv: &[&str]| -> Vec<(Option<u64>, String)> {
        let mut s = b.session_with(argv, EN);
        let got = calls.iter().enumerate().map(|(i, (tool, args))| {
            let r = s.call(10 + i as u64, tool, args);
            let r = result(&r);
            (exit_of(r), text_of(r))
        }).collect();
        assert_eq!(s.end(), 0);
        got
    };
    let keyed = answers(&["mcp", "--key-file", &key_s, "--endpoint", "11155111=http://127.0.0.1:9"]);
    let plain = answers(&["mcp"]);
    for ((tool, _), (k, p)) in calls.iter().zip(keyed.iter().zip(plain.iter())) {
        assert_ne!(k.0, Some(2), "{tool}: not misuse on the key road: {}", k.1);
        assert_eq!(k, p, "{tool}: answered as without the key road");
    }
}


#[test]
fn the_key_road_reads_a_plain_folder_and_leaves_a_desktop_home_where_it_went() {
    const EP: &str = "11155111=http://127.0.0.1:9";
    let mut rows: Vec<String> = Vec::new();
    let mut wrong: Vec<String> = Vec::new();
    for state in ["none", "credential", "desktop"] {
        let b = Bench::new(&format!("kr-{state}"));
        let (plain, key, junk, pw) = (b.root.join("plain"), b.root.join("key"), b.root.join("junk.bak"), b.root.join("pw"));
        let (code, out, _) = b.typed(&["keygen"], EN);
        assert_eq!(code, 0);
        let made = zikaron::json::parse_tests_1_3(&out).expect("keygen answers");
        let address = made.member("address").and_then(Value::as_str).expect("an address").to_string();
        let privkey = made.member("privkey").and_then(Value::as_str).expect("a key").to_string();
        for (at, bytes) in [(&key, format!("{privkey}\n")), (&pw, "pw".to_string())] {
            let mut o = zikaron_os::Options::new();
            o.write(true).create_new(true);
            zikaron_os::owner_only(&mut o).open(at).expect("a file only the owner reads").write_all(bytes.as_bytes()).expect("its bytes");
        }
        std::fs::write(&junk, b"not a backup").expect("junk");
        let (plain_s, key_s, junk_s, pw_s) = (plain.display().to_string(), key.display().to_string(), junk.display().to_string(), pw.display().to_string());
        assert_eq!(b.typed(&["init", "--ledger", &plain_s, "--key-file", &key_s, "--statement", "a plain ledger"], EN).0, 0, "a plain ledger");
        std::fs::create_dir_all(zikaron_seal::envelope::label_path(&b.home).parent().expect("settings")).expect("settings");
        std::fs::write(zikaron_seal::envelope::label_path(&b.home), b"{}").expect("a label: a home the desktop keeps");
        let home_s = b.home.display().to_string();
        let sealed_ledger = b.home.join(zikaron_seal::envelope::LEDGER_DIR).display().to_string();
        let machine_s = b.machine.display().to_string();
        if state == "credential" {
            zikaron_seal::credential::issue(&b.machine, "acct", zikaron_seal::credential::Term { issued: 10, expires: None }).expect("issued");
        }
        let desk = (state == "desktop").then(|| desktop(&b.door(), |_| Some(Reply::OnDesktop.to_bytes())));
        let mut s = b.session_with(&["mcp", "--key-file", &key_s, "--endpoint", EP], EN);
        let mut id = 1;
        for tool in ["face-table", "face-joined", "vault-backup-peek"] {
            let own: Vec<(&str, &str)> = match tool {
                "face-joined" => vec![("root", address.as_str()), ("to", address.as_str())],
                "vault-backup-peek" => vec![("file", junk_s.as_str()), ("backup-password-file", pw_s.as_str())],
                _ => Vec::new(),
            };
            let flags: Vec<String> = own.iter().map(|(k, _)| format!("--{k}")).collect();
            let takes_data = zikaron_cli::verbs::accepts(tool, false).unwrap_or_default().contains(&"data");
            let takes_endpoint = zikaron_cli::verbs::accepts(tool, false).unwrap_or_default().contains(&"endpoint");
            for kind in ["plain", "home"] {
                let folder = if kind == "plain" { &plain_s } else { &home_s };
                let mut args = format!(r#"{{"home":"{folder}""#);
                for (k, v) in &own {
                    args.push_str(&format!(r#","{k}":"{v}""#));
                }
                args.push('}');
                let r = s.call(id, tool, &args);
                id += 1;
                let r = result(&r);
                let mut typed: Vec<&str> = vec![tool];
                match (kind, state) {
                    ("plain", _) => {
                        if takes_endpoint {
                            typed.extend(["--endpoint", EP]);
                        }
                        typed.extend(["--ledger", plain_s.as_str()]);
                    }
                    (_, "credential") => {
                        if takes_data {
                            typed.extend(["--data", machine_s.as_str()]);
                        }
                        typed.extend(["--ledger", sealed_ledger.as_str()]);
                    }
                    _ => typed.extend(["--home", home_s.as_str()]),
                }
                for ((_, v), flag) in own.iter().zip(&flags) {
                    typed.push(flag);
                    typed.push(v);
                }
                let (code, out, err) = b.typed(&typed, EN);
                let out = if code == 2 { err.into_bytes() } else { out };
                let said = text_of(r);
                rows.push(format!("ROW {tool} {state} {kind} exit={:?} {}", exit_of(r), said.trim().chars().take(160).collect::<String>()));
                if (said.trim_end(), exit_of(r)) != (String::from_utf8_lossy(&out).trim_end(), Some(code as u64)) {
                    wrong.push(format!("{tool} {state} {kind}: mcp {said:?} against typed {:?} {}", typed, String::from_utf8_lossy(&out)));
                }
            }
        }
        if let Some((closer, rx)) = desk {
            closer.close();
            let asked: Vec<String> = rx.try_iter().map(|q| q.verb).collect();
            rows.push(format!("ROW desktop asked {asked:?}"));
        }
        s.end();
    }
    for r in &rows {
        eprintln!("{r}");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
