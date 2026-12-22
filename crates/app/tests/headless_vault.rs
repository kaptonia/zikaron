#![cfg(unix)]

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use zikaron::json::Value;

const BIN: &str = env!("CARGO_BIN_EXE_zikaron");
const PASS: &str = "Zk4q8Lm2";
const WRONG: &str = "Zk4q8Lm3";
const WORDS: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";

struct Bench {
    root: PathBuf,
    user: PathBuf,
    secrets: PathBuf,
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

struct Ran {
    exit: i32,
    stdout: String,
    stderr: String,
}

impl Ran {
    fn value(&self) -> Value {
        zikaron::json::parse(self.stdout.as_bytes()).unwrap_or_else(|_| panic!("not an answer: {:?} / {:?}", self.stdout, self.stderr))
    }

    fn word(&self, k: &str) -> String {
        self.value().member(k).and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
    }

    fn refused(&self, exit: i32, reason: &str) {
        assert_eq!((self.exit, self.word("reason").as_str()), (exit, reason), "{} / {}", self.stdout, self.stderr);
    }

    fn misused(&self, first: &str) {
        assert_eq!((self.exit, self.stdout.as_str()), (2, ""), "a misuse: exit 2, nothing on stdout ({})", self.stderr);
        assert!(self.stderr.starts_with(first), "{first}: {}", self.stderr);
    }
}

impl Bench {
    fn new(tag: &str) -> Bench {
        let base = if std::env::temp_dir().as_os_str().len() <= 40 { std::env::temp_dir() } else { PathBuf::from("/tmp") };
        let root = base.join(format!("zkh-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (user, secrets) = (root.join("u"), root.join("s"));
        for d in [&user, &secrets] {
            std::fs::create_dir_all(d).expect("dir");
        }
        let root = std::fs::canonicalize(&root).expect("root");
        Bench { user: root.join("u"), secrets: root.join("s"), root }
    }

    fn secret(&self, name: &str, text: &str, owner_only: bool) -> String {
        let p = self.secrets.join(name);
        let _ = std::fs::remove_file(&p);
        let mut f = zikaron_os::open_owner_only(&p).expect("a secret file");
        std::io::Write::write_all(&mut f, format!("{text}\n").as_bytes()).expect("its bytes");
        if !owner_only {
            zikaron_os::open_to_others(&p, false).expect("open to others");
        }
        p.display().to_string()
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(BIN);
        c.args(args)
            .env_clear()
            .env(zikaron_os::HOME_VAR, &self.user)
            .env("PATH", "/usr/bin:/bin")
            .env("LANG", "en_US.UTF-8")
            .env("ZKA_TIMEOUT_SECS", "5")
            .env(zikaron_net::LOOPBACK_ONLY_VAR, "1")
            .current_dir(&self.root);
        c
    }

    fn run(&self, args: &[&str]) -> Ran {
        let o = self.command(args).stdin(Stdio::null()).output().expect("runs");
        Ran { exit: o.status.code().unwrap_or(-1), stdout: String::from_utf8_lossy(&o.stdout).into_owned(), stderr: String::from_utf8_lossy(&o.stderr).into_owned() }
    }

    fn machine(&self) -> PathBuf {
        zikaron_os::machine::default_dir(&zikaron_os::app_data_dir(&self.user))
    }

    fn listed(&self) -> Vec<(String, Vec<u8>)> {
        let mut out = Vec::new();
        let mut stack = vec![self.user.clone()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else {
                    out.push((p.strip_prefix(&self.user).unwrap_or(&p).display().to_string(), std::fs::read(&p).unwrap_or_default()));
                }
            }
        }
        out.sort();
        out
    }

    fn built(&self, label: &str) -> (String, String, String) {
        let (pass, words) = (self.secret("pass", PASS, true), self.secret_path("words"));
        let r = self.run(&["vault-init", "--passcode-file", &pass, "--mnemonic-out", &words, "--name", "custom", "--label", label, "--statement", "a machine with no window"]);
        assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
        assert_eq!(r.word("state"), "rooted", "{}", r.stdout);
        (r.word("path"), r.word("data"), r.word("entryId"))
    }
}

#[test]
fn a_machine_with_only_a_home_builds_its_vault_from_files_and_its_first_run_lands_as_the_window_lands_it() {
    let b = Bench::new("build");
    let (home, data, genesis) = b.built("server");
    assert_eq!(PathBuf::from(&data), b.machine(), "victim: an operator whose vault lands somewhere the next call does not look");
    let names: Vec<String> = std::fs::read_dir(&data).expect("the machine folder").flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    for want in [zikaron_seal::places::keybox_file_for(app::places::ACCOUNT), zikaron_seal::places::registry_file_for(app::places::ACCOUNT)] {
        assert!(names.contains(&want), "the vault and the identity register the window's first run writes: {want} in {names:?}");
    }
    assert!(!names.iter().any(|n| zikaron_seal::places::credential_file_account(n).is_some()), "no credential and no program key: {names:?}");
    assert!(Path::new(&home).starts_with(&data) && Path::new(&home).join("ledger").is_dir(), "the home opened under the machine: {home}");
    assert!(genesis.starts_with("0x") && genesis.len() == 66, "the home's genesis is written: {genesis}");
    let before = b.listed();
    let again = b.run(&["vault-init", "--passcode-file", &b.secret("pass2", PASS, true), "--mnemonic-file", &b.secret("words2", WORDS, true)]);
    again.refused(1, "E_PIN_SET");
    assert_eq!(b.listed(), before, "victim: one who runs the build again on a machine with a vault; not a byte of it changes");
}

#[test]
fn the_passcode_file_opens_the_vault_for_writes_reads_and_mcp_and_a_wrong_one_is_counted() {
    let b = Bench::new("open");
    let (home, data, _) = b.built("server");
    let pass = b.secret("pass", PASS, true);
    let ledger = format!("{home}/ledger");
    let file = b.root.join("work.txt");
    std::fs::write(&file, "a record from a server").expect("a file");
    let wrote = b.run(&["history", "--ledger", &ledger, "--passcode-file", &pass, "--file", &file.display().to_string()]);
    assert_eq!(wrote.exit, 0, "{} / {}", wrote.stdout, wrote.stderr);
    assert_eq!(wrote.value().member("seq").and_then(Value::as_int), Some(1), "written after the genesis: {}", wrote.stdout);
    let audit = b.run(&["audit", "--ledger", &ledger, "--passcode-file", &pass]);
    assert!(audit.stdout.contains(&wrote.word("entryId")), "read back: {} / {}", audit.stdout, audit.stderr);
    let keys = b.run(&["key-list", "--data", &data, "--passcode-file", &pass]);
    assert_eq!(keys.exit, 0, "{} / {}", keys.stdout, keys.stderr);
    assert!(keys.stdout.contains("\"label\":\"server\""), "the machine's own data reads by the passcode: {}", keys.stdout);
    let chains = b.run(&["chain-list", "--data", &data, "--passcode-file", &pass]);
    assert_eq!(chains.exit, 0, "{} / {}", chains.stdout, chains.stderr);
    let no_pass = b.run(&["key-list", "--data", &data]);
    no_pass.refused(1, "E_CREDENTIAL_MISSING");
    let wrong = b.secret("wrong", WRONG, true);
    let w = b.run(&["key-list", "--data", &data, "--passcode-file", &wrong]);
    w.refused(1, "E_PIN_WRONG");
    assert_eq!(w.word("detail"), "4", "victim: a service told nothing of the tries it has left");
    let w2 = b.run(&["history", "--ledger", &ledger, "--passcode-file", &wrong, "--file", &file.display().to_string()]);
    w2.refused(1, "E_PIN_WRONG");
    assert_eq!(w2.word("detail"), "3", "the ledger road counts the same tries");
    assert_eq!(b.run(&["key-list", "--data", &data, "--passcode-file", &pass]).exit, 0, "the right passcode opens and clears the count");
    let w3 = b.run(&["key-list", "--data", &data, "--passcode-file", &wrong]);
    assert_eq!(w3.word("detail"), "4", "cleared: {}", w3.stdout);
    let mut child = b.command(&["mcp", "--passcode-file", &pass]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("mcp");
    let mut input = child.stdin.take().expect("stdin");
    let (tx, rx) = std::sync::mpsc::channel::<Value>();
    let reader = std::io::BufReader::new(child.stdout.take().expect("stdout"));
    std::thread::spawn(move || {
        for l in reader.lines().map_while(Result::ok) {
            if let Ok(v) = zikaron::json::parse_tests_1_3(l.as_bytes()) {
                let _ = tx.send(v);
            }
        }
    });
    let lines = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#.to_string(),
        format!(r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"key-list","arguments":{{"home":"{home}"}}}}}}"#),
        format!(r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"history","arguments":{{"home":"{home}","file":["{}"]}}}}}}"#, file.display()),
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/list"}"#.to_string(),
    ];
    for l in &lines {
        input.write_all(l.as_bytes()).expect("writes");
        input.write_all(b"\n").expect("writes");
    }
    let mut out: Vec<Value> = Vec::new();
    while out.len() < lines.len() {
        match rx.recv_timeout(std::time::Duration::from_secs(120)) {
            Ok(v) => out.push(v),
            Err(_) => break,
        }
    }
    drop(input);
    let _ = child.wait();
    let answer = |id: u64| out.iter().find(|v| v.member("id").and_then(Value::as_int) == Some(id)).and_then(|v| v.member("result")).and_then(|r| r.member("structuredContent")).cloned().unwrap_or(Value::Null);
    let read = answer(2);
    assert_eq!(read.member("exit").and_then(Value::as_int), Some(0), "an AI app reads the machine's data by the passcode file: {read:?}");
    let written = answer(3);
    assert_eq!(written.member("exit").and_then(Value::as_int), Some(0), "and writes the home: {written:?}");
    let listed = out.iter().find(|v| v.member("id").and_then(Value::as_int) == Some(4)).map(|v| zikaron::json::canon_bytes(v)).unwrap_or_default();
    let listed = String::from_utf8_lossy(&listed);
    assert!(!listed.contains("passcode-file") && !listed.contains("\"vault-init\""), "no tool takes the passcode file or builds a vault");
}

#[test]
fn a_build_the_vault_would_refuse_or_secrets_others_can_read_write_nothing() {
    let b = Bench::new("refuse");
    let (pass, words) = (b.secret("pass", PASS, true), b.secret("words", WORDS, true));
    let open_pass = b.secret("open-pass", PASS, false);
    b.run(&["vault-init", "--passcode-file", &open_pass, "--mnemonic-file", &words]).misused("E_KEY ");
    let open_words = b.secret("open-words", WORDS, false);
    b.run(&["vault-init", "--passcode-file", &pass, "--mnemonic-file", &open_words]).misused("E_KEY --mnemonic-file");
    b.run(&["vault-init", "--passcode-file", &pass, "--mnemonic-file", &words, "--name", "nowhere"]).misused("E_ARGS --name");
    b.run(&["vault-init", "--passcode-file", &pass]).misused("E_ARGS ");
    b.run(&["vault-init", "--passcode-file", &b.secret("short", "1234", true), "--mnemonic-file", &words]).refused(1, "E_PIN_SHAPE");
    let bad = b.run(&["vault-init", "--passcode-file", &pass, "--mnemonic-file", &b.secret("bad", "legal winner thank year", true)]);
    assert_eq!(bad.exit, 1, "{} / {}", bad.stdout, bad.stderr);
    assert!(bad.word("reason").starts_with("E_PHRASE"), "words that are not twelve are refused by name: {}", bad.stdout);
    let made: Vec<String> = b.listed().into_iter().map(|(n, _)| n).filter(|n| n.contains("keys-") || n.contains("identities-")).collect();
    assert!(made.is_empty(), "victim: an operator left with a half-built vault the next build refuses: {made:?}");
    let nohome = b.command(&["vault-init", "--passcode-file", &pass, "--mnemonic-file", &words]).env_remove(zikaron_os::HOME_VAR).stdin(Stdio::null()).output().expect("runs");
    let said = String::from_utf8_lossy(&nohome.stdout);
    assert!(said.contains("\"reason\":\"E_NO_MACHINE\""), "no home and no data folder said by name: {said}");
    let fresh = b.secret_path("fresh-words");
    let r = b.run(&["vault-init", "--passcode-file", &pass, "--mnemonic-out", &fresh, "--name", "custom"]);
    assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
    let phrase = std::fs::read_to_string(&fresh).unwrap_or_default().trim().to_string();
    let two: Vec<&str> = phrase.split(' ').take(2).collect();
    assert!(!r.stdout.contains(&two.join(" ")) && !r.stderr.contains(&two.join(" ")), "the new words are never printed");
    assert_eq!(zikaron_cli::secretfile::read(Path::new(&fresh)).map(|s| s.expose().split(' ').count()).ok(), Some(12), "twelve words, readable by their owner only");
}

#[test]
fn imported_words_build_the_vault_and_leave_the_home_shut_until_the_chain_tail_is_checked() {
    let b = Bench::new("import");
    let (pass, words) = (b.secret("pass", PASS, true), b.secret("words", WORDS, true));
    let r = b.run(&["vault-init", "--passcode-file", &pass, "--mnemonic-file", &words, "--name", "custom", "--label", "imported"]);
    assert_eq!((r.exit, r.word("state").as_str(), r.word("entryId").as_str()), (0, "awaitsTailCheck", ""), "victim: one whose words already own a ledger elsewhere, handed a second root here: {} / {}", r.stdout, r.stderr);
    let ledger = format!("{}/ledger", r.word("path"));
    assert_eq!(std::fs::read_dir(&ledger).map(|d| d.count()).unwrap_or(99), 0, "no entry written: {ledger}");
    let file = b.root.join("work.txt");
    std::fs::write(&file, "a record").expect("a file");
    let w = b.run(&["history", "--ledger", &ledger, "--passcode-file", &pass, "--file", &file.display().to_string()]);
    w.refused(1, "E_READ_ONLY");
    let keys = b.run(&["key-list", "--data", &r.word("data"), "--passcode-file", &pass]);
    assert!(keys.stdout.contains("\"label\":\"imported\""), "the identity is in the vault: {}", keys.stdout);
    let again = b.run(&["vault-init", "--passcode-file", &pass]);
    assert_eq!((again.exit, again.word("state").as_str()), (0, "awaitsTailCheck"), "victim: one whose first run stopped at the tail check, told E_PIN_SET with no way on: {} / {}", again.stdout, again.stderr);
    assert!(again.stderr.contains("vault-init --passcode-file"), "the next step is named: {}", again.stderr);
    b.run(&["vault-init", "--passcode-file", &pass, "--name", "mainnet"]).misused("E_ARGS --name");
    b.run(&["vault-init", "--passcode-file", &pass, "--mnemonic-file", &words]).misused("E_ARGS --mnemonic-file");
    let wrong = b.run(&["vault-init", "--passcode-file", &b.secret("wrong", WRONG, true)]);
    wrong.refused(1, "E_PIN_WRONG");
    assert_eq!(std::fs::read_dir(&ledger).map(|d| d.count()).unwrap_or(99), 0, "still no entry: {ledger}");
}

#[test]
fn five_wrong_passcodes_lock_the_vault_and_say_so() {
    let b = Bench::new("lock");
    let (_, data, _) = b.built("server");
    let wrong = b.secret("wrong", WRONG, true);
    let mut left = Vec::new();
    for _ in 0..5 {
        let r = b.run(&["key-list", "--data", &data, "--passcode-file", &wrong]);
        left.push((r.word("reason"), r.word("detail")));
    }
    assert_eq!(left.last().map(|(r, d)| (r.as_str(), d.as_str())), Some(("E_PIN_WRONG", "0")), "{left:?}");
    let pass = b.secret("pass", PASS, true);
    b.run(&["key-list", "--data", &data, "--passcode-file", &pass]).refused(1, "E_LOCKED_OUT");
}

impl Bench {
    fn secret_path(&self, name: &str) -> String {
        self.secrets.join(name).display().to_string()
    }
}

#[test]
fn a_home_is_opened_with_the_vault_of_the_machine_it_lies_in_whatever_the_environment_points_at() {
    let b = Bench::new("elsewhere");
    let (home, data, _) = b.built("server");
    let pass = b.secret("pass", PASS, true);
    let ledger = format!("{home}/ledger");
    let file = b.root.join("work.txt");
    std::fs::write(&file, "a record written from another environment").expect("a file");
    let other = b.root.join("other-user");
    std::fs::create_dir_all(&other).expect("another user folder");
    let elsewhere = |args: &[&str]| {
        let o = b.command(args).env(zikaron_os::HOME_VAR, &other).stdin(Stdio::null()).output().expect("runs");
        Ran { exit: o.status.code().unwrap_or(-1), stdout: String::from_utf8_lossy(&o.stdout).into_owned(), stderr: String::from_utf8_lossy(&o.stderr).into_owned() }
    };
    let wrote = elsewhere(&["history", "--ledger", &ledger, "--passcode-file", &pass, "--file", &file.display().to_string()]);
    assert_eq!(wrote.exit, 0, "victim: a script whose environment names another machine folder than the home's; the vault the home lies in opens: {} / {}", wrote.stdout, wrote.stderr);
    let audit = elsewhere(&["audit", "--ledger", &ledger, "--passcode-file", &pass]);
    assert!(audit.stdout.contains(&wrote.word("entryId")), "read back the same way: {} / {}", audit.stdout, audit.stderr);
    let keys = elsewhere(&["key-list", "--data", &data, "--passcode-file", &pass]);
    assert_eq!(keys.exit, 0, "the data folder given is the machine of that call: {} / {}", keys.stdout, keys.stderr);
    assert!(!other.join(zikaron_os::machine::APP_DIR).join(zikaron_seal::places::keybox_file_for(app::places::ACCOUNT)).exists(), "nothing built in the folder the environment named");
}

#[test]
fn a_status_asked_with_a_wrong_passcode_says_so_and_does_not_hide_the_try() {
    let b = Bench::new("status-wrong");
    let (_, data, _) = b.built("server");
    let wrong = b.secret("wrong", WRONG, true);
    let r = b.run(&["vault-status", "--data", &data, "--passcode-file", &wrong]);
    r.refused(1, "E_PIN_WRONG");
    assert_eq!(r.word("detail"), "4", "victim: a script polling the status with a wrong passcode file, its tries spent unseen");
    let pass = b.secret("pass", PASS, true);
    let ok = b.run(&["vault-status", "--data", &data, "--passcode-file", &pass]);
    assert_eq!(ok.exit, 0, "{} / {}", ok.stdout, ok.stderr);
}

#[test]
fn an_mcp_opened_by_passcode_with_no_user_folder_in_its_environment_gives_a_local_tool_the_machine_its_home_lies_in() {
    let b = Bench::new("mcp-no-env");
    let (home, _, _) = b.built("server");
    let pass = b.secret("pass", PASS, true);
    let mut child = b.command(&["mcp", "--passcode-file", &pass]).env_remove(zikaron_os::HOME_VAR).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("mcp");
    let mut input = child.stdin.take().expect("stdin");
    let (tx, rx) = std::sync::mpsc::channel::<Value>();
    let reader = std::io::BufReader::new(child.stdout.take().expect("stdout"));
    std::thread::spawn(move || {
        for l in reader.lines().map_while(Result::ok) {
            if let Ok(v) = zikaron::json::parse_tests_1_3(l.as_bytes()) {
                let _ = tx.send(v);
            }
        }
    });
    let lines = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#.to_string(),
        format!(r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"key-list","arguments":{{"home":"{home}"}}}}}}"#),
    ];
    for l in &lines {
        input.write_all(l.as_bytes()).expect("writes");
        input.write_all(b"\n").expect("writes");
    }
    let mut out: Vec<Value> = Vec::new();
    while out.len() < lines.len() {
        match rx.recv_timeout(std::time::Duration::from_secs(120)) {
            Ok(v) => out.push(v),
            Err(_) => break,
        }
    }
    drop(input);
    let _ = child.wait();
    let read = out.iter().find(|v| v.member("id").and_then(Value::as_int) == Some(2)).and_then(|v| v.member("result")).and_then(|r| r.member("structuredContent")).cloned().unwrap_or(Value::Null);
    assert_eq!(read.member("exit").and_then(Value::as_int), Some(0), "victim: an agent on a machine with no desktop, started by a passcode file with no user folder in its environment, whose local tool would look for the machine in the environment instead of the one its home lies in: {read:?}");
}

#[test]
fn a_home_written_with_no_user_folder_in_the_environment_reads_its_writer_note_in_the_machine_it_lies_in() {
    let b = Bench::new("pens-no-env");
    let (home, _, _) = b.built("server");
    let pass = b.secret("pass", PASS, true);
    let file = b.root.join("work.txt");
    std::fs::write(&file, "a record from a service with no user folder").expect("a file");
    let o = b.command(&["history", "--ledger", &format!("{home}/ledger"), "--passcode-file", &pass, "--file", &file.display().to_string()]).env_remove(zikaron_os::HOME_VAR).stdin(Stdio::null()).output().expect("runs");
    let wrote = Ran { exit: o.status.code().unwrap_or(-1), stdout: String::from_utf8_lossy(&o.stdout).into_owned(), stderr: String::from_utf8_lossy(&o.stderr).into_owned() };
    assert_eq!(wrote.exit, 0, "victim: a service run with no user folder writing to a home whose machine folder it lies in, refused as though no machine could be found: {} / {}", wrote.stdout, wrote.stderr);
}

#[test]
fn a_home_handed_over_from_another_environment_is_handed_over_on_the_machine_it_lies_in() {
    let b = Bench::new("pens-elsewhere");
    let (home, _, _) = b.built("server");
    let pass = b.secret("pass", PASS, true);
    let ledger = format!("{home}/ledger");
    let other = b.root.join("other-user");
    std::fs::create_dir_all(&other).expect("another user folder");
    let elsewhere = |args: &[&str]| {
        let o = b.command(args).env(zikaron_os::HOME_VAR, &other).stdin(Stdio::null()).output().expect("runs");
        Ran { exit: o.status.code().unwrap_or(-1), stdout: String::from_utf8_lossy(&o.stdout).into_owned(), stderr: String::from_utf8_lossy(&o.stderr).into_owned() }
    };
    let handoff = b.secrets.join("handoff").display().to_string();
    let given = elsewhere(&["hand-over", "--ledger", &ledger, "--passcode-file", &pass, "--out", &handoff]);
    assert_eq!(given.exit, 0, "{} / {}", given.stdout, given.stderr);
    let file = b.root.join("after.txt");
    std::fs::write(&file, "a record after the handoff").expect("a file");
    let here = b.run(&["history", "--ledger", &ledger, "--passcode-file", &pass, "--file", &file.display().to_string()]);
    here.refused(1, "E_HANDED_OFF");
    let there = elsewhere(&["history", "--ledger", &ledger, "--passcode-file", &pass, "--file", &file.display().to_string()]);
    there.refused(1, "E_HANDED_OFF");
    assert!(b.machine().join(zikaron_seal::pens::FILE).is_file(), "victim: one who hands a home over from a script whose environment names another machine folder; the note must bind the machine the home lies in, which the desktop there reads too");
    assert!(!other.join(zikaron_os::machine::APP_DIR).join(zikaron_seal::pens::FILE).exists(), "no note left in the folder the environment named");
}

#[test]
fn an_mcp_write_to_a_home_takes_the_road_of_the_machine_the_home_lies_in_whatever_the_environment_points_at() {
    let b = Bench::new("mcp-road-elsewhere");
    let (home, _, _) = b.built("server");
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    zikaron_seal::credential::issue(&b.machine(), app::places::ACCOUNT, zikaron_seal::credential::Term { issued: now, expires: None }).expect("a credential on the home's machine");
    let other = b.root.join("other-user");
    std::fs::create_dir_all(&other).expect("another user folder");
    let file = b.root.join("work.txt");
    std::fs::write(&file, "a record through mcp").expect("a file");
    let typed = b.command(&["history", "--ledger", &format!("{home}/ledger"), "--file", &file.display().to_string()]).env(zikaron_os::HOME_VAR, &other).stdin(Stdio::null()).output().expect("runs");
    let typed = zikaron::json::parse(&typed.stdout).unwrap_or(Value::Null);
    let mut child = b.command(&["mcp"]).env(zikaron_os::HOME_VAR, &other).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("mcp");
    let mut input = child.stdin.take().expect("stdin");
    let (tx, rx) = std::sync::mpsc::channel::<Value>();
    let reader = std::io::BufReader::new(child.stdout.take().expect("stdout"));
    std::thread::spawn(move || {
        for l in reader.lines().map_while(Result::ok) {
            if let Ok(v) = zikaron::json::parse_tests_1_3(l.as_bytes()) {
                let _ = tx.send(v);
            }
        }
    });
    let lines = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#.to_string(),
        format!(r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"history","arguments":{{"home":"{home}","file":"{}"}}}}}}"#, file.display()),
    ];
    for l in &lines {
        input.write_all(l.as_bytes()).expect("writes");
        input.write_all(b"\n").expect("writes");
    }
    let mut out: Vec<Value> = Vec::new();
    while out.len() < lines.len() {
        match rx.recv_timeout(std::time::Duration::from_secs(120)) {
            Ok(v) => out.push(v),
            Err(_) => break,
        }
    }
    drop(input);
    let _ = child.wait();
    let wrote = out.iter().find(|v| v.member("id").and_then(Value::as_int) == Some(2)).and_then(|v| v.member("result")).and_then(|r| r.member("structuredContent")).and_then(|c| c.member("answer")).cloned().unwrap_or(Value::Null);
    assert_ne!(wrote.member("reason").and_then(Value::as_str), Some("E_DESKTOP"), "victim: an agent on a machine whose credential lies with the home, its environment naming another folder, sent down the desktop's road to a closed desktop: {wrote:?}");
    assert_eq!(wrote.member("reason"), typed.member("reason"), "the MCP write answers as the same write typed by hand in the same environment: {wrote:?} / {typed:?}");
}

#[test]
fn a_home_outside_every_machine_folder_with_no_user_folder_in_the_environment_names_the_missing_machine_alike_on_both_desk_roads() {
    let b = Bench::new("by-home-no-machine");
    let (_, data, _) = b.built("server");
    let pass = b.secret("pass", PASS, true);
    let moved = b.root.join("elsewhere").join("home");
    let changed = b.run(&["home-change", "--data", &data, "--passcode-file", &pass, "--dir", &moved.display().to_string()]);
    assert_eq!(changed.exit, 0, "{} / {}", changed.stdout, changed.stderr);
    let docs = b.root.join("docs");
    std::fs::create_dir_all(&docs).expect("a folder");
    std::fs::write(docs.join("a.txt"), "a record").expect("a file");
    let bare = |args: &[&str]| {
        let o = b.command(args).env_remove(zikaron_os::HOME_VAR).stdin(Stdio::null()).output().expect("runs");
        Ran { exit: o.status.code().unwrap_or(-1), stdout: String::from_utf8_lossy(&o.stdout).into_owned(), stderr: String::from_utf8_lossy(&o.stderr).into_owned() }
    };
    let by_ledger = bare(&["history", "--ledger", &moved.join("ledger").display().to_string(), "--passcode-file", &pass, "--dir", &docs.display().to_string()]);
    let by_home = bare(&["history", "--home", &moved.display().to_string(), "--file", &docs.join("a.txt").display().to_string()]);
    by_ledger.refused(4, "E_DESKTOP");
    assert_eq!(by_ledger.word("detail"), "NO_MACHINE", "victim: a script branching on the detail the contract lists, given none on this road: {} / {}", by_ledger.stdout, by_ledger.stderr);
    assert_eq!((by_ledger.exit, by_ledger.stdout.as_str()), (by_home.exit, by_home.stdout.as_str()), "both roads to the desktop answer the missing machine alike");
}

fn chosen_with_no_window(tag: &str, name: &str, on_the_rooted_home: bool) -> Vec<u64> {
    let b = Bench::new(tag);
    let (_, data, _) = b.built("first");
    let pass = b.secret("pass", PASS, true);
    if !on_the_rooted_home {
        let made = b.run(&["key-new", "--data", &data, "--passcode-file", &pass, "--mnemonic-out", &b.secret_path("words2"), "--label", "second"]);
        assert_eq!(made.exit, 0, "{} / {}", made.stdout, made.stderr);
    }
    let chose = b.run(&["network-choose", "--data", &data, "--passcode-file", &pass, "--name", name]);
    assert_eq!(chose.exit, 0, "{} / {}", chose.stdout, chose.stderr);
    let listed = b.run(&["chain-list", "--data", &data, "--passcode-file", &pass]);
    assert_eq!(listed.exit, 0, "{} / {}", listed.stdout, listed.stderr);
    let v = listed.value();
    let rows = v.member("chains").and_then(Value::as_arr).map(|a| a.to_vec()).unwrap_or_default();
    let words = |c: &Value, k: &str| c.member(k).and_then(Value::as_arr).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect::<Vec<_>>()).unwrap_or_default();
    let mut chains = Vec::new();
    for (i, c) in rows.iter().enumerate() {
        let id = c.member("chain").and_then(Value::as_int).unwrap_or(0);
        let row = app::deploy::KNOWN.iter().find(|d| d.chain_id == id).unwrap_or_else(|| panic!("{id}: a row of the table"));
        let standing = c.member("standing").and_then(|s| s.as_str().map(str::to_string)).unwrap_or_default();
        assert_eq!(standing, if i == 0 { "write" } else { "watch" }, "{id}: the first writes, the others watch");
        assert_eq!(c.member("nodes").and_then(Value::as_int), Some(row.nodes.len() as u64), "{id}: the row's public nodes; victim: a chain read through fewer witnesses than the table gives");
        assert_eq!(words(c, "logIndexes").len(), row.log_indexes.len(), "{id}: the row's log index in use; victim: a chain asked every log of its public nodes alone");
        assert!(!words(c, "logIndexes").is_empty() && words(c, "logIndexesIdle").is_empty(), "{id}: none idle: {}", listed.stdout);
        chains.push(id);
    }
    if app::deploy::is_test_row(name) {
        let fixed = b.run(&["chain-remove", "--data", &data, "--passcode-file", &pass, "--chain", "11155420"]);
        fixed.refused(1, "E_TEST_MODE_FIXED");
    }
    chains
}

#[test]
fn a_home_chosen_mainnet_from_the_command_line_lays_the_three_preset_chains() {
    assert_eq!(chosen_with_no_window("main3", "mainnet", false), vec![1, 10, 8_453], "guards a home built with no window laid as the window lays it; victim: a server watching one chain where the desktop watches three");
}

#[test]
fn a_home_chosen_for_test_mode_from_the_command_line_lays_the_three_test_chains() {
    assert_eq!(chosen_with_no_window("test3", "sepolia", false), vec![11_155_111, 11_155_420, 84_532], "guards a test home built with no window laid as the window lays it; victim: a server in test mode missing a testnet");
}

#[test]
fn a_rooted_home_with_no_writing_chain_choosing_mainnet_lays_the_three_preset_chains() {
    assert_eq!(chosen_with_no_window("root3", "mainnet", true), vec![1, 10, 8_453], "guards a home whose ledger came before its network laid as a new one; victim: a server built with --name custom watching one chain where the desktop watches three");
}

#[test]
fn a_rooted_home_with_no_writing_chain_choosing_the_test_row_is_in_test_mode_with_the_three_test_chains() {
    assert_eq!(chosen_with_no_window("roott3", "sepolia", true), vec![11_155_111, 11_155_420, 84_532], "guards a home whose ledger came before its network taking test mode as a new one; victim: a server meaning to test writing to Sepolia outside test mode");
}
