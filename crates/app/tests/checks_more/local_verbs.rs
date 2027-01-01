use app::action::{apply, apply_settled, Action, Applied};
use app::shell::Shell;
use app::task::Kind;
use std::path::{Path, PathBuf};
use zikaron::json::Value;
use zikaron_glue::door::Reply;

const PIN: &str = "27618394";
const BIN: &str = env!("CARGO_BIN_EXE_zikaron");
const WORDS: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const WORDS_TOO: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";

struct Ran {
    exit: i32,
    stdout: String,
    stderr: String,
}

impl Ran {
    fn value(&self) -> Value {
        zikaron::json::parse(self.stdout.as_bytes()).unwrap_or_else(|_| panic!("not an answer: {:?} / {:?}", self.stdout, self.stderr))
    }

    fn member(&self, k: &str) -> Option<Value> {
        self.value().member(k).cloned()
    }

    fn reason(&self) -> String {
        self.member("reason").and_then(|r| r.as_str().map(str::to_string)).unwrap_or_default()
    }

    fn word(&self, k: &str) -> String {
        self.member(k).and_then(|r| r.as_str().map(str::to_string)).unwrap_or_default()
    }

    fn misused(&self) {
        assert_eq!((self.exit, self.stdout.as_str()), (2, ""), "a misuse: exit 2, nothing on stdout ({})", self.stderr);
    }
}

fn scratch(tag: &str) -> PathBuf {
    let base = if std::env::temp_dir().as_os_str().len() <= 40 { std::env::temp_dir() } else { PathBuf::from("/tmp") };
    let d = base.join(format!("zklv-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("scratch");
    std::fs::canonicalize(&d).expect("scratch")
}

fn command(args: &[&str], user: &Path, envs: &[(&str, &str)]) -> std::process::Command {
    let mut c = std::process::Command::new(BIN);
    c.args(args)
        .env(zikaron_os::HOME_VAR, user)
        .env_remove(app::home::HOME_ENV)
        .env_remove(zikaron_seal::credential::PASS_ENV)
        .env_remove(zikaron_os::cli_path::ENV_DIR)
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANGUAGE")
        .env("LANG", "en_US.UTF-8")
        .env_remove(app::own::ASKS_OUT);
    for (k, v) in envs {
        c.env(k, v);
    }
    c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
    c
}

fn ran(o: std::process::Output) -> Ran {
    Ran { exit: o.status.code().unwrap_or(-1), stdout: String::from_utf8_lossy(&o.stdout).into_owned(), stderr: String::from_utf8_lossy(&o.stderr).into_owned() }
}

fn alone(args: &[&str], user: &Path, envs: &[(&str, &str)]) -> Ran {
    ran(zikaron_os::spawn(&mut command(args, user, envs)).expect("spawn").wait_with_output().expect("ran"))
}

fn through(shell: &mut Shell, args: &[&str], user: &Path) -> Ran {
    let mut child = zikaron_os::spawn(&mut command(args, user, &[])).expect("spawn");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !matches!(child.try_wait(), Ok(Some(_))) && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    ran(child.wait_with_output().expect("ran"))
}

fn user_pointing_at(machine: &Path, root: &Path) -> PathBuf {
    let user = root.join("u");
    let dir = app::home::pointer_dir(&user);
    std::fs::create_dir_all(&dir).expect("pointer folder");
    std::fs::write(dir.join(app::home::POINTER), app::home::machine_pointer_bytes(machine)).expect("pointer");
    user
}

fn boot() -> Shell {
    super::vault_open();
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = Shell::boot(zikaron_ui::skin::dress(&ctx));
    shell.reread_vault();
    shell
}

fn homed(shell: &mut Shell, at: &Path) -> PathBuf {
    super::seated(shell, at);
    answers!(apply(shell, Action::OpenHome { root: at.display().to_string() }), Applied::Homed { .. });
    shell.drain();
    std::fs::canonicalize(at).expect("home")
}

fn settings_of(home: &Path) -> app::settings::Settings {
    app::settings::Settings::read(&app::home::Home::open(home).expect("home")).expect("settings")
}

fn settings_bytes(home: &Path) -> Vec<u8> {
    let h = app::home::Home::open(home).expect("home");
    std::fs::read(h.dir(app::home::Slot::Settings).join(app::settings::FILE)).unwrap_or_default()
}

fn files_under(d: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![d.to_path_buf()];
    while let Some(x) = stack.pop() {
        for e in std::fs::read_dir(&x).into_iter().flatten().flatten() {
            if e.path().is_dir() {
                stack.push(e.path());
            }
            out.push(e.path());
        }
    }
    out.sort();
    out
}

#[test]
fn the_six_answer_through_the_desktop_as_the_one_table_says() {
    if super::alone_in(module_path!(), "the_six_answer_through_the_desktop_as_the_one_table_says") {
        return;
    }
    let root = scratch("desk");
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("h"));
    shell.commit_settings(|s| s.put_write(31337, app::key::Address([0x11; 20]), 0, Vec::new())).expect("a chain");
    let machine = app::home::machine_dir().expect("machine");
    let user = user_pointing_at(&machine, &root);
    assert!(shell.door.is_some(), "the desktop's door is open");
    let h = home.display().to_string();
    let r = through(&mut shell, &["auto-anchor", "--home", &h, "--auto", "on"], &user);
    assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"ok":true,"state":"on"}"#), "{}", r.stderr);
    assert!(shell.settings.auto_anchor && settings_of(&home).auto_anchor, "on in the shell and on disk");
    let r = through(&mut shell, &["audit-every", "--home", &h, "--secs", "3600"], &user);
    assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"ok":true,"secs":3600}"#), "{}", r.stderr);
    assert_eq!(settings_of(&home).audit_every, 3600);
    let r = through(&mut shell, &["zone-set", "--home", &h, "--zone", "utc"], &user);
    assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"ok":true,"state":"utc"}"#), "{}", r.stderr);
    assert_eq!(settings_of(&home).zone, Some(app::when::Zone::Utc));
    let r = through(&mut shell, &["proxy-set", "--home", &h, "--way", "http://me:hunter2@127.0.0.1:9"], &user);
    assert_eq!(r.exit, 0, "{}", r.stderr);
    assert!(r.word("way").contains("127.0.0.1:9") && !r.stdout.contains("hunter2") && !r.stderr.contains("hunter2"), "the password is kept out: {} / {}", r.stdout, r.stderr);
    let r = through(&mut shell, &["proxy-set", "--home", &h, "--way", "http://me:hunter2@"], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_SETTINGS_SHAPE".to_string()), "{}", r.stdout);
    assert!(!r.stdout.contains("hunter2") && !r.stderr.contains("hunter2"), "refused without it too: {} / {}", r.stdout, r.stderr);
    answers!(through(&mut shell, &["proxy-set", "--home", &h, "--way", "system"], &user).exit, 0);
    let r = through(&mut shell, &["endpoints-set", "--home", &h, "--endpoint", "31337=http://127.0.0.1:1", "--endpoint", "31337=http://127.0.0.1:2"], &user);
    assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"count":2,"ok":true}"#), "{}", r.stderr);
    assert_eq!(settings_of(&home).endpoints().len(), 2);
    let r = through(&mut shell, &["endpoints-set", "--home", &h, "--endpoint", "not-a-node"], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_SETTINGS_SHAPE".to_string()), "the action's own judgement, by name: {}", r.stdout);
    assert_eq!(settings_of(&home).endpoints().len(), 2, "nothing written");
    let r = through(&mut shell, &["endpoints-set", "--home", &h], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_FIELD_MISSING".to_string()), "none given names no chain: refused by name: {}", r.stdout);
    assert_eq!(settings_of(&home).endpoints().len(), 2, "nothing written");
    let r = through(&mut shell, &["endpoints-set", "--home", &h, "--endpoint", "31337="], &user);
    assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"count":0,"ok":true}"#), "a chain named with no node: its table emptied: {}", r.stderr);
    assert!(settings_of(&home).endpoints().is_empty());
    let r = through(&mut shell, &["endpoints-set", "--home", &h, "--endpoint", "10=http://127.0.0.1:3"], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_CHAIN_NOT_ADDED".to_string()), "a chain this home has not added: {}", r.stdout);
    let links = root.join("links");
    std::fs::create_dir_all(&links).expect("links");
    // SAFETY: this test runs alone in its own process (`alone_in`) and no other thread reads the variable while it is set.
    unsafe { std::env::set_var(zikaron_os::cli_path::ENV_DIR, &links) };
    let beside = zikaron_os::cli_path::beside_this_program().expect("beside this program");
    let r = through(&mut shell, &["cli-path", "--home", &h, "--open", "on"], &user);
    if !beside.exists() {
        assert_eq!((r.exit, r.reason()), (1, "E_CLI_PATH_UNSUPPORTED".to_string()), "no command line beside the desktop: its landing answers that: {}", r.stdout);
    }
    let laid = !beside.exists() && std::fs::copy(BIN, &beside).is_ok();
    let r = through(&mut shell, &["cli-path", "--home", &h], &user);
    assert_eq!(r.exit, 0, "{}", r.stderr);
    let first = r.word("state");
    assert!(["on", "off", "unsupported"].contains(&first.as_str()), "{first}");
    if first != "unsupported" {
        let r = through(&mut shell, &["cli-path", "--home", &h, "--open", "on"], &user);
        assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"ok":true,"state":"on"}"#), "followed to its landing: {}", r.stderr);
        assert!(laid_in(&links, &beside), "the command is put in the given place");
        let r = through(&mut shell, &["cli-path", "--home", &h, "--open", "off"], &user);
        assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"ok":true,"state":"off"}"#), "{}", r.stderr);
        assert!(!laid_in(&links, &beside), "and taken out of it");
        take_the_place(&links);
        let r = through(&mut shell, &["cli-path", "--home", &h, "--open", "on"], &user);
        assert_eq!((r.exit, r.reason()), (1, "E_CLI_PATH_TAKEN".to_string()), "a landing that fails answers its cause: {}", r.stdout);
    }
    if first != "unsupported" {
        use zikaron_os::cli_path::{State, NAME, PATH_STAND_IN, USER_INSTALLED_STAND_IN};
        let _ = std::fs::remove_file(links.join(PATH_STAND_IN));
        let _ = std::fs::remove_file(links.join(NAME));
        let folder = beside.parent().expect("its folder").display().to_string();
        std::fs::write(links.join(USER_INSTALLED_STAND_IN), &folder).expect("an install record");
        std::fs::write(links.join(PATH_STAND_IN), &folder).expect("the installer's PATH entry");
        answers!(apply(&mut shell, Action::ReadCliPath), Applied::CliPathRead(State::Provided));
        assert_eq!(shell.cli_path, Some(State::Provided), "the row reads the shell's reading");
        let r = through(&mut shell, &["cli-path", "--home", &h], &user);
        assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"ok":true,"state":"provided"}"#), "{}", r.stderr);
        let before = what_is_in(&links);
        for open in ["on", "off"] {
            let r = through(&mut shell, &["cli-path", "--home", &h, "--open", open], &user);
            assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"ok":true,"state":"provided"}"#), "the installer's command line is left as it is: {}", r.stderr);
            assert!(what_is_in(&links) == before && std::fs::read_to_string(links.join(PATH_STAND_IN)).ok().as_deref() == Some(folder.as_str()) && std::fs::symlink_metadata(links.join(NAME)).is_err(), "nothing written");
        }
        std::fs::remove_file(links.join(PATH_STAND_IN)).expect("left off PATH");
        answers!(apply(&mut shell, Action::ReadCliPath), Applied::CliPathRead(State::InstalledWithoutPath));
        assert_eq!(shell.cli_path, Some(State::InstalledWithoutPath), "installed without its PATH entry: the row reads that");
        let r = through(&mut shell, &["cli-path", "--home", &h], &user);
        assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"ok":true,"state":"unsupported"}"#), "not provided: {}", r.stderr);
        let before = what_is_in(&links);
        for open in ["on", "off"] {
            let r = through(&mut shell, &["cli-path", "--home", &h, "--open", open], &user);
            assert_eq!((r.exit, r.reason()), (1, "E_CLI_PATH_UNSUPPORTED".to_string()), "the app does not write it either, and says why: {}", r.stdout);
            assert!(r.stderr.contains(zikaron_os::cli_path::WITHOUT_PATH) || r.stdout.contains(zikaron_os::cli_path::WITHOUT_PATH), "{} / {}", r.stdout, r.stderr);
            assert!(what_is_in(&links) == before && !links.join(PATH_STAND_IN).exists() && std::fs::symlink_metadata(links.join(NAME)).is_err(), "nothing written");
        }
        let settings = super::code_only(&super::read_src_file("window/settings.rs").expect("the settings page"));
        assert!(settings.contains("State::Provided => (true, false, t(Key::CliPathProvidedSay).to_string())"), "the row shows on, cannot be switched, and says the installer provides it");
        assert!(settings.contains("State::InstalledWithoutPath => (false, false, t(Key::CliPathWithoutPathSay).to_string())"), "the row shows off, cannot be switched, and says the installer left it off PATH");
        std::fs::remove_file(links.join(USER_INSTALLED_STAND_IN)).expect("removed");
    }
    if laid {
        let _ = std::fs::remove_file(&beside);
    }
    // SAFETY: as above, alone in its own process.
    unsafe { std::env::remove_var(zikaron_os::cli_path::ENV_DIR) };
    let came = shell.door.as_ref().map(|d| d.came()).unwrap_or(0);
    for args in [
        vec!["auto-anchor", "--home", &h, "--auto", "maybe"],
        vec!["audit-every", "--home", &h, "--secs", "an hour"],
        vec!["zone-set", "--home", &h, "--zone", "UTC"],
        vec!["cli-path", "--home", &h, "--open", "yes"],
        vec!["auto-anchor", "--home", &h],
        vec!["auto-anchor", "--home", &h, "--data", machine.to_str().expect("utf-8"), "--auto", "on"],
        vec!["auto-anchor", "--auto", "on"],
    ] {
        through(&mut shell, &args, &user).misused();
    }
    assert_eq!(shell.door.as_ref().map(|d| d.came()).unwrap_or(0), came, "a misuse never reaches the desktop");
    assert!(settings_of(&home).auto_anchor, "left as it was");
    answers!(apply(&mut shell, Action::Lock), Applied::LockedUp);
    let r = through(&mut shell, &["auto-anchor", "--home", &h, "--auto", "off"], &user);
    assert_eq!((r.exit, r.reason()), (4, "E_DESKTOP".to_string()), "locked: as every homed verb answers");
    answers!(apply_settled(&mut shell, Action::Unlock { pin: PIN.into() }), Applied::Unlocked);
    assert!(settings_of(&home).auto_anchor, "nothing written");
    let _ = std::fs::remove_dir_all(&root);
}

fn credentialed(shell: &mut Shell) -> String {
    answers!(apply_settled(shell, Action::SetCliAlone { lasts: app::machine::Lasts::Never, pin: PIN.into() }), Applied::CliAloneSet(Some(None)));
    match apply_settled(shell, Action::CliPassAdd { note: "tests".into(), pin: PIN.into() }) {
        Applied::CliPassAdded { pass, .. } => pass.expose().to_string(),
        other => panic!("a program key: {other:?}"),
    }
}

#[test]
fn the_six_answer_by_the_credential_on_the_data_and_name_the_home() {
    if super::alone_in(module_path!(), "the_six_answer_by_the_credential_on_the_data_and_name_the_home") {
        return;
    }
    let root = scratch("data");
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("h"));
    shell.commit_settings(|s| s.put_write(31337, app::key::Address([0x11; 20]), 0, Vec::new())).expect("a chain");
    let machine = app::home::machine_dir().expect("machine");
    let key = credentialed(&mut shell);
    drop(shell);
    let user = root.join("nobody");
    std::fs::create_dir_all(&user).expect("user");
    let m = machine.display().to_string();
    let pass = [(zikaron_seal::credential::PASS_ENV, key.as_str())];
    let r = alone(&["auto-anchor", "--data", &m, "--auto", "on"], &user, &pass);
    assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
    assert_eq!((r.word("state"), placed(r.word("path"))), ("on".to_string(), placed(&home)), "the home this data opens, named: {}", r.stdout);
    assert!(settings_of(&home).auto_anchor);
    let r = alone(&["audit-every", "--data", &m, "--secs", "60"], &user, &pass);
    assert_eq!((r.exit, r.member("secs")), (0, Some(Value::Int(60))), "{}", r.stderr);
    let r = alone(&["zone-set", "--data", &m, "--zone", "system"], &user, &pass);
    assert_eq!((r.exit, r.word("state")), (0, "system".to_string()), "{}", r.stderr);
    assert_eq!(settings_of(&home).zone, Some(app::when::Zone::System));
    let r = alone(&["endpoints-set", "--data", &m, "--endpoint", "31337=http://127.0.0.1:1"], &user, &pass);
    assert_eq!((r.exit, r.member("count")), (0, Some(Value::Int(1))), "{}", r.stderr);
    let r = alone(&["proxy-set", "--data", &m, "--way", "socks5://me:hunter2@127.0.0.1:9"], &user, &pass);
    assert_eq!(r.exit, 0, "{}", r.stderr);
    assert!(r.member("path").is_none(), "a machine setting names no home: {}", r.stdout);
    assert!(r.word("way").contains("127.0.0.1:9") && !r.stdout.contains("hunter2") && !r.stderr.contains("hunter2"), "{}", r.stdout);
    let links = root.join("links");
    std::fs::create_dir_all(&links).expect("links");
    let l = links.display().to_string();
    let linked = [(zikaron_seal::credential::PASS_ENV, key.as_str()), (zikaron_os::cli_path::ENV_DIR, l.as_str())];
    let r = alone(&["cli-path", "--data", &m], &user, &linked);
    assert_eq!(r.exit, 0, "{}", r.stderr);
    assert!(r.member("path").is_none(), "the terminal is the whole machine's: {}", r.stdout);
    if r.word("state") != "unsupported" {
        let r = alone(&["cli-path", "--data", &m, "--open", "on"], &user, &linked);
        assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"ok":true,"state":"on"}"#), "waited out to its landing: {}", r.stderr);
        assert!(laid_in(&links, Path::new(BIN)));
        let r = alone(&["cli-path", "--data", &m, "--open", "off"], &user, &linked);
        assert_eq!((r.exit, r.word("state")), (0, "off".to_string()), "{}", r.stderr);
        assert!(!laid_in(&links, Path::new(BIN)), "and taken out of it");
    }
    let before = settings_bytes(&home);
    let held = zikaron_seal::writer::take(&home, &machine).expect("the writer lock");
    assert!(matches!(held.took, zikaron_seal::writer::Took::Writer), "held here as the desktop would");
    let r = alone(&["zone-set", "--data", &m, "--zone", "utc"], &user, &pass);
    assert_eq!((r.exit, r.reason(), r.word("token")), (1, "E_HOME_HELD".to_string(), "HOME_HELD".to_string()), "{}", r.stdout);
    let r2 = alone(&["auto-anchor", "--data", &m, "--auto", "off"], &user, &pass);
    assert_eq!(r2.reason(), "E_HOME_HELD");
    assert_eq!(settings_bytes(&home), before, "nothing written while the desktop writes");
    let r = alone(&["proxy-set", "--data", &m, "--way", "none"], &user, &pass);
    assert_eq!((r.exit, r.word("way")), (0, "none".to_string()), "a machine setting takes no home's lock: {}", r.stdout);
    drop(held);
    let tries = app::keybox::tries_left().expect("tries");
    let r = alone(&["zone-set", "--data", &m, "--zone", "utc"], &user, &[]);
    assert_eq!((r.exit, r.reason()), (1, "E_CREDENTIAL_PASS_MISSING".to_string()), "{}", r.stdout);
    let wrong = format!("{}{}", zikaron_seal::credential::PASS_PREFIX, "ab".repeat(32));
    let r = alone(&["zone-set", "--data", &m, "--zone", "utc"], &user, &[(zikaron_seal::credential::PASS_ENV, wrong.as_str())]);
    assert_eq!((r.exit, r.reason()), (1, "E_CREDENTIAL_PASS_UNKNOWN".to_string()), "{}", r.stdout);
    assert!(!r.stdout.contains(&wrong[4..]) && !r.stderr.contains(&wrong[4..]), "the key is not said back");
    assert_eq!(app::keybox::tries_left().expect("tries"), tries, "no passcode try is counted");
    assert_eq!(settings_bytes(&home), before, "and nothing written");
    let bare = root.join("bare");
    std::fs::create_dir_all(&bare).expect("bare");
    std::fs::copy(machine.join(app::places::keybox_file()), bare.join(app::places::keybox_file())).expect("a vault and no credential");
    let laid = files_under(&bare);
    let b = bare.display().to_string();
    let r = alone(&["zone-set", "--data", &b, "--zone", "utc"], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_CREDENTIAL_MISSING".to_string()), "{}", r.stdout);
    assert_eq!(files_under(&bare), laid, "nothing laid in it");
    zikaron_seal::credential::issue(&bare, app::places::key_account(), zikaron_seal::credential::Term { issued: 1, expires: Some(2) }).expect("an expired credential");
    let r = alone(&["zone-set", "--data", &b, "--zone", "utc"], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_CREDENTIAL_EXPIRED".to_string()), "{}", r.stdout);
    let empty = root.join("empty");
    std::fs::create_dir_all(&empty).expect("empty");
    alone(&["zone-set", "--data", &empty.display().to_string(), "--zone", "utc"], &user, &pass).misused();
    assert!(files_under(&empty).is_empty(), "not a machine's folder: nothing laid in it");
    let absent = root.join("absent");
    alone(&["zone-set", "--data", &absent.display().to_string(), "--zone", "utc"], &user, &pass).misused();
    assert!(!absent.exists(), "not made");
    alone(&["zone-set", "--zone", "utc"], &user, &pass).misused();
    alone(&["zone-set", "--data", &m, "--zone", "local"], &user, &pass).misused();
    alone(&["history", "--data", &m, "--ledger", &home.join("ledger").display().to_string()], &user, &pass).misused();
    assert_eq!(settings_bytes(&home), before, "no misuse wrote");
    let _ = std::fs::remove_dir_all(&root);
}

fn import(shell: &mut Shell, words: &str, label: &str) {
    let form = app::action::ImportForm::Words(words.to_string().into());
    let started = apply(shell, Action::ImportIdentity { form, seat: app::roles::Role::Author, label: label.into(), network: app::deploy::CUSTOM.into() });
    assert!(!matches!(started, Applied::Trouble(_)), "{label}: {started:?}");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while (shell.tasks.in_flight(Kind::Vault) || shell.tasks.in_flight(Kind::Seat)) && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    shell.drain();
    shell.vault_said = None;
}

fn answered(shell: &mut Shell, act: Action) -> (Vec<Reply>, Option<PathBuf>) {
    let place = shell.door.as_ref().map(|d| zikaron_glue::door::place(&app::home::machine_dir().expect("machine"), d.home()));
    let (tx, rx) = std::sync::mpsc::channel();
    shell.door_act(tx, act);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let mut got = Vec::new();
    while got.is_empty() && std::time::Instant::now() < until {
        shell.drain();
        got.extend(rx.try_iter());
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    shell.drain();
    got.extend(rx.try_iter());
    (got, place)
}

#[test]
fn a_home_changing_action_through_the_door_is_answered_before_its_door_closes() {
    if super::alone_in(module_path!(), "a_home_changing_action_through_the_door_is_answered_before_its_door_closes") {
        return;
    }
    let mut shell = boot();
    import(&mut shell, WORDS, "a");
    assert!(shell.door.is_some(), "the door is open on the first home");
    let before = shell.home.as_ref().map(|h| h.root().to_path_buf());
    let (got, place) = { let to = shell.other_role(); answered(&mut shell, Action::SwitchRole { to }) };
    let done = |r: &Reply| match r {
        Reply::Done { answer } => zikaron::json::parse(answer.as_bytes()).ok(),
        _ => None,
    };
    assert_eq!(got.len(), 1, "one answer, and no `closed` after it: {got:?}");
    assert_eq!(done(&got[0]).and_then(|v| v.member("role").and_then(|r| r.as_str().map(str::to_string))), Some("grantee".to_string()), "the answer is what was done: {got:?}");
    assert_ne!(shell.home.as_ref().map(|h| h.root().to_path_buf()), before, "the home changed");
    let place = place.expect("the door's place");
    assert_eq!(zikaron_os::door::connect(&place).err().map(|e| e.kind()), Some(std::io::ErrorKind::NotFound), "the first home's door closed after it answered");
    assert!(shell.door.is_some(), "and the door follows the new home");
    import(&mut shell, WORDS_TOO, "b");
    let a = app::register::read().ok().flatten().and_then(|r| r.rows.iter().find(|x| x.label == "a").map(|x| x.id.clone())).expect("the first identity");
    let before = shell.home.as_ref().map(|h| h.root().to_path_buf());
    let (got, place) = answered(&mut shell, Action::SwitchIdentity { id: a.clone() });
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(matches!(&got[0], Reply::Done { .. }), "answered with what was done, not `closed`: {got:?}");
    assert_ne!(shell.home.as_ref().map(|h| h.root().to_path_buf()), before);
    assert_eq!(zikaron_os::door::connect(&place.expect("place")).err().map(|e| e.kind()), Some(std::io::ErrorKind::NotFound));
    let (got, _) = answered(&mut shell, Action::SwitchIdentity { id: a });
    assert!(matches!(&got[..], [Reply::Done { answer }] if answer.contains("\"kept\":true")), "the one already open: kept, answered at once: {got:?}");
}

fn owner_only(dir: &Path, name: &str, text: &str) -> String {
    let p = dir.join(name);
    zikaron_glue::landing::land_bytes_for(zikaron_glue::landing::Readers::Owner, &p, text.as_bytes()).expect("owner-only");
    p.display().to_string()
}

fn digests(dirs: &[&Path]) -> Vec<(PathBuf, [u8; 32])> {
    dirs.iter().flat_map(|d| files_under(d)).filter(|p| p.is_file()).map(|p| {
        let b = std::fs::read(&p).unwrap_or_default();
        (p, zikaron::cryptox::sha256(&b))
    }).collect()
}

fn rows_of(r: &Ran, k: &str) -> Vec<Value> {
    match r.member(k) {
        Some(Value::Arr(xs)) => xs,
        other => panic!("{k}: {other:?} in {}", r.stdout),
    }
}

fn placed(p: impl AsRef<Path>) -> String {
    let p = p.as_ref();
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()).display().to_string()
}

fn landed_whole(r: &Ran, entries: u64, home: &str) {
    assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
    let v = r.value();
    let keys: Vec<&str> = match &v {
        Value::Obj(ms) => ms.iter().map(|(k, _)| k.as_str()).collect(),
        _ => Vec::new(),
    };
    assert_eq!(keys, ["entries", "ok", "path"], "{}", r.stdout);
    assert_eq!((v.member("entries"), v.member("ok")), (Some(&Value::Int(entries)), Some(&Value::Bool(true))), "{}", r.stdout);
    assert_eq!(placed(r.word("path")), placed(home), "{}", r.stdout);
}

fn laid_in(links: &Path, program: &Path) -> bool {
    if cfg!(windows) {
        let Some(dir) = program.parent() else { return false };
        let listed = std::fs::read_to_string(links.join(zikaron_os::cli_path::PATH_STAND_IN)).unwrap_or_default();
        listed.split(';').filter(|e| !e.trim().is_empty()).any(|e| placed(e.trim()) == placed(dir))
    } else {
        std::fs::symlink_metadata(links.join(zikaron_os::cli_path::NAME)).is_ok()
    }
}

fn take_the_place(links: &Path) {
    if cfg!(windows) {
        let other = links.join("someone-else");
        std::fs::create_dir_all(&other).expect("another folder");
        std::fs::write(other.join(format!("{}.exe", zikaron_os::cli_path::NAME)), b"someone else's").expect("taken");
        std::fs::write(links.join(zikaron_os::cli_path::PATH_STAND_IN), other.display().to_string()).expect("on the path");
    } else {
        std::fs::write(links.join(zikaron_os::cli_path::NAME), b"someone else's").expect("taken");
    }
}

fn at(v: &Value, k: &str) -> String {
    match v.member(k) {
        Some(Value::Str(s)) => s.clone(),
        Some(other) => String::from_utf8_lossy(&zikaron::json::canon_bytes(other)).into_owned(),
        None => String::new(),
    }
}

fn identity_id(label: &str) -> String {
    app::register::read().ok().flatten().and_then(|r| r.rows.iter().find(|x| x.label == label).map(|x| x.id.clone())).unwrap_or_else(|| panic!("no identity {label}"))
}

const BACKUP_PASSWORD: &str = "a-backup-password-hunter2";

#[test]
fn the_keys_answer_through_the_desktop_and_the_vault_ones_stay_on_it() {
    if super::alone_in(module_path!(), "the_keys_answer_through_the_desktop_and_the_vault_ones_stay_on_it") {
        return;
    }
    let root = scratch("keysdesk");
    let mut shell = boot();
    import(&mut shell, WORDS, "a");
    let machine = app::home::machine_dir().expect("machine");
    let user = user_pointing_at(&machine, &root);
    let home = |shell: &Shell| shell.home.as_ref().map(|h| std::fs::canonicalize(h.root()).expect("home").display().to_string()).expect("a home");
    let h = home(&shell);
    let a = identity_id("a");
    let r = through(&mut shell, &["key-list", "--home", &h], &user);
    assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
    let keys = rows_of(&r, "keys");
    assert_eq!(keys.iter().map(|k| (at(k, "id"), at(k, "role"))).collect::<Vec<_>>(), vec![(a.clone(), "author".to_string()), (a.clone(), "grantee".to_string())], "one row for each role the identity holds: {}", r.stdout);
    assert_eq!(keys.iter().map(|k| at(k, "current")).collect::<Vec<_>>(), ["true", "false"], "the role it stands in now");
    let grantee_address = at(&keys[1], "address");
    let r = through(&mut shell, &["key-list", "--home", &h, "--role", "grantee"], &user);
    assert_eq!(rows_of(&r, "keys").len(), 1, "filtered by role: {}", r.stdout);
    let r = through(&mut shell, &["key-label", "--home", &h, "--id", &grantee_address, "--label", "renamed"], &user);
    assert_eq!((r.exit, r.word("id"), r.word("label")), (0, a.clone(), "renamed".to_string()), "named by an address it holds: {}", r.stdout);
    let r = through(&mut shell, &["key-label", "--home", &h, "--id", "nobody-at-all", "--label", "x"], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_NO_IDENTITY".to_string()), "{}", r.stdout);
    let r = through(&mut shell, &["role-switch", "--home", &h, "--role", "author"], &user);
    assert_eq!((r.exit, r.word("role"), r.member("kept")), (0, "author".to_string(), Some(Value::Bool(true))), "already there: what is: {}", r.stdout);
    let r = through(&mut shell, &["role-switch", "--home", &h, "--role", "grantee"], &user);
    assert_eq!((r.exit, r.word("role"), r.word("id"), r.member("kept")), (0, "grantee".to_string(), a.clone(), Some(Value::Bool(false))), "{} / {}", r.stdout, r.stderr);
    assert_eq!(shell.settings.role, app::roles::Role::Grantee);
    let h = home(&shell);
    let out = root.join("新的助记词.txt");
    let r = through(&mut shell, &["key-new", "--home", &h, "--mnemonic-out", &out.display().to_string(), "--label", "b", "--role", "author"], &user);
    assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
    let b = identity_id("b");
    assert_eq!((r.word("id"), r.word("role"), r.word("label")), (b.clone(), "author".to_string(), "b".to_string()), "{}", r.stdout);
    let words = std::fs::read_to_string(&out).expect("the words landed");
    assert_eq!(words.trim_end().split(' ').count(), 12, "the recovery phrase, one line");
    assert!(zikaron_os::is_owner_only(&out).expect("perms"), "readable by its owner only");
    assert!(!r.stdout.contains(words.trim_end()) && !r.stderr.contains(words.split(' ').next().unwrap_or("-")), "never said back");
    assert_eq!(placed(r.word("path")), placed(home(&shell)), "the home the new identity stands in");
    let made = app::register::read().ok().flatten().map(|r| r.rows.len());
    let h = home(&shell);
    through(&mut shell, &["key-new", "--home", &h, "--mnemonic-out", &out.display().to_string()], &user).misused();
    assert_eq!(app::register::read().ok().flatten().map(|r| r.rows.len()), made, "a words file already there: nothing made");
    let w = owner_only(&root, "words-too", &format!("{WORDS_TOO}\n"));
    let r = through(&mut shell, &["key-import", "--home", &h, "--mnemonic-file", &w, "--label", "c"], &user);
    assert_eq!((r.exit, r.word("source"), r.member("restored")), (0, "words".to_string(), Some(Value::Bool(false))), "{} / {}", r.stdout, r.stderr);
    assert!(!r.stdout.contains("legal winner"), "the words are not said back");
    let h = home(&shell);
    let r = through(&mut shell, &["identity-switch", "--home", &h, "--id", "renamed"], &user);
    assert_eq!((r.exit, r.word("id"), r.member("kept")), (0, a.clone(), Some(Value::Bool(false))), "by its name: {} / {}", r.stdout, r.stderr);
    let h = home(&shell);
    let r = through(&mut shell, &["identity-switch", "--home", &h, "--id", &a], &user);
    assert_eq!((r.exit, r.member("kept")), (0, Some(Value::Bool(true))), "{}", r.stdout);
    let taken = through(&mut shell, &["key-label", "--home", &h, "--id", &b, "--label", "renamed"], &user);
    assert_eq!((taken.exit, taken.reason()), (1, "E_IDENTITY_NAME_TAKEN".to_string()), "a name another identity holds: {}", taken.stdout);
    let r = through(&mut shell, &["key-label", "--home", &h, "--id", &a, "--label", "renamed"], &user);
    assert_eq!((r.exit, r.word("label")), (0, "renamed".to_string()), "its own name again: {}", r.stdout);
    let r = through(&mut shell, &["identity-switch", "--home", &h, "--id", "nobody-at-all"], &user);
    assert_eq!((r.exit, r.reason(), r.word("detail")), (1, "E_NO_IDENTITY".to_string(), "nobody-at-all".to_string()), "{}", r.stdout);
    assert!(r.stderr.contains("No such identity"), "the line says no identity was found: {}", r.stderr);
    answers!(apply_settled(&mut shell, Action::NameIdentity { id: b.clone(), label: a.clone() }), Applied::IdentityNamed { .. });
    let r = through(&mut shell, &["identity-switch", "--home", &h, "--id", &a], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_IDENTITY_AMBIGUOUS".to_string()), "one identity's id, another's name: neither: {}", r.stdout);
    let backups = root.join("backups");
    let pw = owner_only(&root, "backup-password", &format!("{BACKUP_PASSWORD}\n"));
    let started = apply_settled(&mut shell, Action::ExportBackup { pin: PIN.into(), password: BACKUP_PASSWORD.into(), again: BACKUP_PASSWORD.into(), dir: backups.display().to_string() });
    assert!(matches!(started, Applied::Started(Kind::Backup)), "{started:?}");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while shell.tasks.in_flight(Kind::Backup) && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    shell.drain();
    let backup = files_under(&backups).into_iter().find(|p| p.is_file()).expect("a backup");
    let r = through(&mut shell, &["vault-backup-peek", "--home", &h, "--file", &backup.display().to_string(), "--backup-password-file", &pw], &user);
    assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
    assert_eq!(r.member("summary").and_then(|s| s.member("identities").cloned()), Some(Value::Int(3)), "{}", r.stdout);
    assert!(!r.stdout.contains("hunter2") && !r.stderr.contains("hunter2"));
    let came = shell.door.as_ref().map(|d| d.came()).unwrap_or(0);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let open = owner_only(&root, "open", "hunter2\n");
        std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o644)).expect("open to others");
        let r = through(&mut shell, &["vault-backup-peek", "--home", &h, "--file", &backup.display().to_string(), "--backup-password-file", &open], &user);
        r.misused();
        assert!(r.stderr.starts_with("E_KEY --backup-password-file") && !r.stderr.contains("hunter2"), "{}", r.stderr);
    }
    for args in [
        vec!["key-import", "--home", &h, "--mnemonic-file", &w, "--keystore", &w],
        vec!["key-import", "--home", &h],
        vec!["key-import", "--home", &h, "--mnemonic-file", &w, "--role", "author"],
        vec!["key-import", "--home", &h, "--keystore", &w, "--role", "author"],
        vec!["role-switch", "--home", &h, "--role", "judge"],
        vec!["key-new", "--home", &h],
        vec!["key-list", "--home", &h, "--data", machine.to_str().expect("utf-8")],
    ] {
        through(&mut shell, &args, &user).misused();
    }
    assert_eq!(shell.door.as_ref().map(|d| d.came()).unwrap_or(0), came, "a misuse never reaches the desktop");
    let before = digests(&[&machine, Path::new(&h)]);
    for verb in ["key-export", "key-delete", "key-words", "key-primary", "vault-status", "vault-backup", "vault-reset", "vault-reseal"] {
        let r = through(&mut shell, &[verb, "--home", &h], &user);
        assert_eq!((r.exit, r.stdout.as_str()), (1, r#"{"ok":false,"reason":"E_ON_DESKTOP"}"#), "{verb}: {}", r.stderr);
    }
    assert_eq!(shell.door.as_ref().map(|d| d.came()).unwrap_or(0), came, "the desktop is not asked");
    assert_eq!(digests(&[&machine, Path::new(&h)]), before, "nothing written on that road");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_keys_and_the_vault_answer_by_the_credential_with_no_passcode_try() {
    if super::alone_in(module_path!(), "the_keys_and_the_vault_answer_by_the_credential_with_no_passcode_try") {
        return;
    }
    let root = scratch("keysdata");
    let mut shell = boot();
    import(&mut shell, WORDS, "a");
    let machine = app::home::machine_dir().expect("machine");
    let first_home = shell.home.as_ref().map(|h| std::fs::canonicalize(h.root()).expect("home")).expect("a home");
    let key = credentialed(&mut shell);
    drop(shell);
    let a = identity_id("a");
    let user = root.join("nobody");
    std::fs::create_dir_all(&user).expect("user");
    let m = machine.display().to_string();
    let pass = [(zikaron_seal::credential::PASS_ENV, key.as_str())];
    let tries = app::keybox::tries_left().expect("tries");
    let r = alone(&["vault-status", "--data", &m], &user, &pass);
    assert_eq!((r.exit, r.member("locked"), r.member("wrongCount")), (0, Some(Value::Bool(false)), Some(Value::Int(0))), "{} / {}", r.stdout, r.stderr);
    assert_eq!(rows_of(&r, "identities").len(), 2, "opened by the credential: the identities listed: {}", r.stdout);
    let r = alone(&["vault-status", "--data", &m], &user, &[]);
    assert_eq!((r.exit, r.member("locked"), r.member("identities")), (0, Some(Value::Bool(false)), None), "no program key: no refusal, no list: {}", r.stdout);
    let r = alone(&["key-list", "--data", &m, "--role", "author"], &user, &pass);
    assert_eq!((r.exit, rows_of(&r, "keys").len()), (0, 1), "{}", r.stdout);
    let out = root.join("words.txt");
    let r = alone(&["key-new", "--data", &m, "--mnemonic-out", &out.display().to_string(), "--label", "b", "--role", "grantee"], &user, &pass);
    assert_eq!((r.exit, r.word("role"), r.word("label")), (0, "grantee".to_string(), "b".to_string()), "{} / {}", r.stdout, r.stderr);
    let b = identity_id("b");
    assert!(zikaron_os::is_owner_only(&out).expect("perms") && !r.stdout.contains(std::fs::read_to_string(&out).expect("words").trim_end()));
    assert!(!r.word("path").is_empty(), "{}", r.stdout);
    let nowhere = root.join("no-folder").join("words.txt");
    let r = alone(&["key-new", "--data", &m, "--mnemonic-out", &nowhere.display().to_string(), "--label", "u"], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_WORDS_UNWRITTEN".to_string()), "made, and said so: {} / {}", r.stdout, r.stderr);
    let u = identity_id("u");
    assert!(r.word("detail").contains(&u), "the refusal names the identity made: {}", r.stdout);
    let r = alone(&["key-delete", "--data", &m, "--id", &u], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_DELETE_UNBACKED".to_string()), "its words never landed: not backed: {}", r.stdout);
    let r = alone(&["key-label", "--data", &m, "--id", &b, "--label", "bee"], &user, &pass);
    assert_eq!((r.exit, r.word("label")), (0, "bee".to_string()), "{}", r.stdout);
    let r = alone(&["identity-switch", "--data", &m, "--id", &a], &user, &pass);
    assert_eq!((r.exit, r.word("id"), r.member("kept")), (0, a.clone(), Some(Value::Bool(false))), "{} / {}", r.stdout, r.stderr);
    let held_in = |id: &str, seat: app::roles::Role| app::register::read().ok().flatten().and_then(|reg| reg.find(id).and_then(|row| row.home(seat))).and_then(|h| std::fs::canonicalize(h).ok()).map(|h| h.display().to_string()).unwrap_or_default();
    assert_eq!((r.word("role"), placed(r.word("path"))), ("author".to_string(), placed(held_in(&a, app::roles::Role::Author))), "it is entered at the seat it was left in, not the one in use, and names the home it opens: {}", r.stdout);
    let r = alone(&["role-switch", "--data", &m, "--role", "grantee"], &user, &pass);
    assert_eq!((r.exit, r.word("role"), r.member("kept")), (0, "grantee".to_string(), Some(Value::Bool(false))), "{} / {}", r.stdout, r.stderr);
    let r = alone(&["role-switch", "--data", &m, "--role", "author"], &user, &pass);
    assert_eq!((r.exit, r.word("role"), r.member("kept")), (0, "author".to_string(), Some(Value::Bool(false))), "{} / {}", r.stdout, r.stderr);
    assert_eq!(placed(r.word("path")), placed(&first_home), "{}", r.stdout);
    let r = alone(&["role-switch", "--data", &m, "--role", "author"], &user, &pass);
    assert_eq!((r.exit, r.member("kept")), (0, Some(Value::Bool(true))), "{}", r.stdout);
    let pw = owner_only(&root, "pw", &format!("{BACKUP_PASSWORD}\n"));
    let keys = root.join("keys");
    let r = alone(&["key-export", "--data", &m, "--keystore-passphrase-file", &pw, "--dir", &keys.display().to_string()], &user, &pass);
    assert_eq!((r.exit, r.word("id"), r.word("role")), (0, a.clone(), "author".to_string()), "{} / {}", r.stdout, r.stderr);
    assert!(Path::new(&r.word("path")).is_file() && Path::new(&placed(r.word("path"))).starts_with(placed(&keys)), "{}", r.stdout);
    let backups = root.join("backups");
    let r = alone(&["vault-backup", "--data", &m, "--backup-password-file", &pw, "--dir", &backups.display().to_string()], &user, &pass);
    assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
    let made = r.word("path");
    assert!(Path::new(&made).is_file() && r.member("path").is_some(), "{}", r.stdout);
    let r2 = alone(&["vault-backup-peek", "--file", &made, "--backup-password-file", &pw], &user, &[]);
    assert_eq!((r2.exit, r2.member("summary")), (0, r.member("summary")), "peeked with no data folder: {} / {}", r2.stdout, r2.stderr);
    let short = owner_only(&root, "short", "short\n");
    let r = alone(&["vault-backup", "--data", &m, "--backup-password-file", &short, "--dir", &backups.display().to_string()], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_PASSWORD_SHORT".to_string()), "{}", r.stdout);
    let r = alone(&["key-delete", "--data", &m, "--id", "bee"], &user, &pass);
    assert_eq!((r.exit, r.word("id"), r.member("deleted"), r.member("ledgerKept")), (0, b.clone(), Some(Value::Bool(true)), Some(Value::Bool(true))), "{} / {}", r.stdout, r.stderr);
    let r = alone(&["key-delete", "--data", &m, "--id", &a], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_PRIMARY_DELETE".to_string()), "{}", r.stdout);
    assert_eq!(app::keybox::tries_left().expect("tries"), tries, "no passcode try was counted on any road");
    let r = alone(&["vault-reset", "--data", &m], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_KEYBOX_NOT_EMPTY".to_string()), "{}", r.stdout);
    let before = digests(&[&machine]);
    for verb in ["key-words", "key-primary", "vault-reseal"] {
        let r = alone(&[verb, "--data", &m], &user, &pass);
        assert_eq!((r.exit, r.stdout.as_str()), (1, r#"{"ok":false,"reason":"E_ON_DESKTOP"}"#), "{verb}: {}", r.stderr);
    }
    assert_eq!(digests(&[&machine]), before, "nothing written on that road");
    let held = zikaron_seal::writer::take(&first_home, &machine).expect("the writer lock");
    assert!(matches!(held.took, zikaron_seal::writer::Took::Writer));
    let registry = digests(&[&machine]);
    let r = alone(&["key-label", "--data", &m, "--id", &a, "--label", "held"], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_HOME_HELD".to_string()), "{}", r.stdout);
    assert_eq!(digests(&[&machine]), registry, "nothing written while the desktop writes");
    drop(held);
    for args in [vec!["key-new", "--data", &m], vec!["key-import", "--data", &m], vec!["role-switch", "--data", &m, "--role", "both"], vec!["vault-status"], vec!["vault-backup-peek", "--file", &made]] {
        alone(&args, &user, &pass).misused();
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_empty_vault_is_reset_by_the_credential_and_takes_its_credential_with_it() {
    if super::alone_in(module_path!(), "an_empty_vault_is_reset_by_the_credential_and_takes_its_credential_with_it") {
        return;
    }
    let root = scratch("reset");
    let dir = root.join("machine");
    std::fs::create_dir_all(&dir).expect("machine");
    let account = app::places::ACCOUNT;
    let vault = zikaron_seal::keybox::vault(dir.clone(), zikaron_seal::places::keybox_file_for(account), zikaron_seal::places::keybox_lock_file_for(account));
    zikaron_seal::keybox::set_light_kdf(None);
    zikaron_seal::keybox::set_pin(&vault, PIN).expect("an empty vault");
    zikaron_seal::credential::issue(&dir, account, zikaron_seal::credential::Term { issued: 1, expires: None }).expect("a credential");
    let (pass, _) = zikaron_seal::keybox::with_master(|mk| zikaron_seal::credential::add(&dir, account, mk, "t", 1)).expect("held").expect("a program key");
    let key = pass.text();
    let user = root.join("nobody");
    std::fs::create_dir_all(&user).expect("user");
    let r = alone(&["vault-reset", "--data", &dir.display().to_string()], &user, &[(zikaron_seal::credential::PASS_ENV, key.as_str())]);
    assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"ok":true}"#), "{}", r.stderr);
    assert!(!vault.path().exists(), "the vault is gone");
    assert!(!zikaron_seal::credential::path(&dir, account).exists(), "and its credential with it");
    let _ = std::fs::remove_dir_all(&root);
}

fn fixture_copy(to: &Path) -> usize {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mirror-0.1.2/author");
    for p in files_under(&from).into_iter().filter(|p| p.is_file()) {
        let at = to.join(p.strip_prefix(&from).expect("under it"));
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("a folder");
        std::fs::copy(&p, &at).expect("copied");
    }
    app::mirror::verify(to).expect("the copy verifies").len()
}

fn on_chain(m: &str) -> Option<String> {
    Some(
        match m {
            "eth_chainId" => "\"0x7a69\"",
            "eth_blockNumber" => "\"0x10\"",
            "eth_getBlockByNumber" => r#"{"baseFeePerGas":"0x3b9aca00","number":"0x10","timestamp":"0x64"}"#,
            "eth_getLogs" => "[]",
            _ => "null",
        }
        .to_string(),
    )
}

fn chained(home: &Path, node: &str) {
    let h = app::home::Home::open(home).expect("home");
    let mut s = app::settings::Settings::read(&h).expect("settings");
    super::write_on(&mut s, 31337, Some(app::key::Address([0x11; 20])));
    s.network = Some(app::deploy::CUSTOM.to_string());
    super::nodes_on(&mut s, vec![format!("31337={node}")]);
    s.write(&h).expect("written");
}

fn kept_bytes(home: &Path) -> Vec<Vec<u8>> {
    let read = |p: app::fault::Fault| -> Vec<u8> { panic!("{p:?}") };
    let file = |r: Result<PathBuf, app::fault::Fault>| r.map(|p| std::fs::read(p).unwrap_or_default()).unwrap_or_else(read);
    vec![file(app::machine::path()), file(app::machine::sealed_path()), file(app::register::path()), settings_bytes(home)]
}

fn int(r: &Ran, k: &str) -> u64 {
    match r.member(k) {
        Some(Value::Int(n)) => n,
        other => panic!("{k}: {other:?} in {}", r.stdout),
    }
}

#[test]
fn the_home_verbs_answer_through_the_desktop() {
    if super::alone_in(module_path!(), "the_home_verbs_answer_through_the_desktop") {
        return;
    }
    let root = scratch("homedesk");
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("h"));
    let machine = app::home::machine_dir().expect("machine");
    let user = user_pointing_at(&machine, &root);
    let h = home.display().to_string();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let slot = app::home::Home::open(&home).expect("home").dir(app::home::Slot::Settings);
        std::fs::set_permissions(&slot, std::fs::Permissions::from_mode(0o500)).expect("settings shut");
        let r = through(&mut shell, &["network-choose", "--home", &h, "--name", app::deploy::CUSTOM], &user);
        std::fs::set_permissions(&slot, std::fs::Permissions::from_mode(0o700)).expect("settings open");
        assert_eq!((r.exit, r.reason()), (1, "E_DENIED".to_string()), "the home's settings not written: refused by name, never answered as chosen: {}", r.stdout);
    }
    let r = through(&mut shell, &["network-choose", "--home", &h, "--name", app::deploy::CUSTOM], &user);
    assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"filled":false,"network":"custom","ok":true}"#), "no ledger yet: chosen: {}", r.stderr);
    let old = root.join("旧账本");
    let n = fixture_copy(&old);
    let r = through(&mut shell, &["adopt", "--home", &h, "--dir", &old.display().to_string()], &user);
    assert_eq!((r.exit, int(&r, "entries"), int(&r, "linked")), (0, n as u64, n as u64), "{} / {}", r.stdout, r.stderr);
    assert!(!r.word("state").is_empty() && shell.rooted, "the self-audit's label; the home has a ledger now: {}", r.stdout);
    let empty = root.join("empty");
    std::fs::create_dir_all(&empty).expect("empty");
    let r = through(&mut shell, &["adopt", "--home", &h, "--dir", &empty.display().to_string()], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_NOT_ADOPTABLE".to_string()), "{}", r.stdout);
    let node = super::rpc_node(on_chain);
    chained(&home, &node);
    shell.hydrate(&app::home::Home::open(&home).expect("home")).expect("reread");
    let other = app::deploy::KNOWN.iter().find(|d| d.chain_id != 31337).expect("a row").name;
    let before = kept_bytes(&home);
    let r = through(&mut shell, &["network-choose", "--home", &h, "--name", other], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_NETWORK_OTHER_CHAIN".to_string()), "{}", r.stdout);
    assert_eq!(kept_bytes(&home), before, "the machine, the identity and the home left as they were");
    let r = through(&mut shell, &["network-choose", "--home", &h, "--name", app::deploy::CUSTOM], &user);
    assert_eq!((r.exit, r.word("network")), (0, "custom".to_string()), "{}", r.stdout);
    assert_eq!(settings_of(&home).chain_id(), Some(31337), "the chain it is on stays");
    through(&mut shell, &["network-choose", "--home", &h, "--name", "nowhere"], &user).misused();
    let r = through(&mut shell, &["home-measure", "--home", &h], &user);
    assert_eq!((r.exit, int(&r, "entries")), (0, n as u64), "{} / {}", r.stdout, r.stderr);
    assert!(int(&r, "bytes") > 0 && r.member("records").is_some(), "{}", r.stdout);
    let r = through(&mut shell, &["home-cap", "--home", &h, "--bytes", "5000000"], &user);
    assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"bytes":5000000,"ok":true}"#), "{}", r.stderr);
    assert_eq!(settings_of(&home).cap_bytes, 5_000_000);
    let r = through(&mut shell, &["home-cap", "--home", &h, "--bytes", "0"], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_SETTINGS_SHAPE".to_string()), "{}", r.stdout);
    let came = shell.door.as_ref().map(|d| d.came()).unwrap_or(0);
    for args in [vec!["home-cap", "--home", &h, "--bytes", "ten"], vec!["home-cap", "--home", &h, "--bytes", "9007199254740992"], vec!["home-cap", "--home", &h], vec!["home-change", "--home", &h], vec!["network-choose", "--home", &h]] {
        through(&mut shell, &args, &user).misused();
    }
    assert_eq!(shell.door.as_ref().map(|d| d.came()).unwrap_or(0), came, "a misuse never reaches the desktop");
    assert_eq!(settings_of(&home).cap_bytes, 5_000_000);
    let r = through(&mut shell, &["take-writer", "--home", &h], &user);
    assert_eq!((r.exit, r.word("mode"), placed(r.word("path"))), (0, "writer".to_string(), placed(&h)), "the door is open only while this machine writes: what is: {}", r.stdout);
    let mirrors = root.join("镜像");
    std::fs::create_dir_all(&mirrors).expect("mirrors");
    let r = through(&mut shell, &["mirror-export", "--home", &h, "--out", &mirrors.display().to_string()], &user);
    assert_eq!((r.exit, int(&r, "entries")), (0, n as u64), "{} / {}", r.stdout, r.stderr);
    assert!(Path::new(&placed(r.word("path"))).starts_with(placed(&mirrors)) && Path::new(&r.word("path")).is_dir() && r.member("toppedUp").is_some() && r.member("added").is_some(), "{}", r.stdout);
    let pw = owner_only(&root, "pw", "a-backup-password\n");
    answers!(apply(&mut shell, Action::ReadIdentities), Applied::Identities(_));
    assert!(shell.unfetched.is_some(), "adopted, not yet checked against the chain");
    answers!(apply(&mut shell, Action::CheckTail { every: false }), Applied::Started(Kind::Fetch));
    flown(&mut shell, Kind::Fetch);
    let r = through(&mut shell, &["ledger-fetch", "--home", &h, "--file", &pw, "--backup-password-file", &pw], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_NOTHING_TO_FETCH".to_string()), "nothing marked to fetch: {}", r.stdout);
    assert!(r.stderr.contains("no ledger waiting to be fetched") && !r.stderr.contains("not in this ledger"), "the line says what is so: {}", r.stderr);
    let place = zikaron_glue::door::place(&machine, &home);
    let moved = root.join("另一处家");
    let r = through(&mut shell, &["home-change", "--home", &h, "--dir", &moved.display().to_string()], &user);
    assert_eq!((r.exit, r.word("mode")), (0, "writer".to_string()), "answered before the door it came by closed: {} / {}", r.stdout, r.stderr);
    let h2 = std::fs::canonicalize(&moved).expect("opened").display().to_string();
    assert_eq!(placed(r.word("path")), placed(&h2), "{}", r.stdout);
    assert_eq!(shell.home.as_ref().map(|x| std::fs::canonicalize(x.root()).expect("home").display().to_string()), Some(h2.clone()));
    shell.drain();
    assert_eq!(zikaron_os::door::connect(&place).err().map(|e| e.kind()), Some(std::io::ErrorKind::NotFound), "the first home's door closed after it answered");
    let to = root.join("搬到这里");
    let r = through(&mut shell, &["home-move", "--home", &h2, "--dir", &to.display().to_string()], &user);
    assert_eq!(r.exit, 0, "answered at its landing, before the door closed: {} / {}", r.stdout, r.stderr);
    let h3 = std::fs::canonicalize(&to).expect("moved").display().to_string();
    assert_eq!(placed(r.word("path")), placed(&h3), "{}", r.stdout);
    assert_eq!(shell.home.as_ref().map(|x| std::fs::canonicalize(x.root()).expect("home").display().to_string()), Some(h3.clone()));
    let inside = Path::new(&h3).join("里头");
    let r = through(&mut shell, &["home-move", "--home", &h3, "--dir", &inside.display().to_string()], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_INSIDE_HOME".to_string()), "{}", r.stdout);
    let taken = root.join("已有东西");
    std::fs::create_dir_all(&taken).expect("taken");
    std::fs::write(taken.join("x"), b"x").expect("something there");
    let r = through(&mut shell, &["home-move", "--home", &h3, "--dir", &taken.display().to_string()], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_OCCUPIED".to_string()), "a move that fails in the background is answered at its landing: {} / {}", r.stdout, r.stderr);
    let file = root.join("一个档");
    std::fs::write(&file, b"v").expect("a file");
    let r = through(&mut shell, &["home-move", "--home", &h3, "--dir", &file.display().to_string()], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_OCCUPIED".to_string()), "a file where the home would go: taken, refused by name at its landing: {} / {}", r.stdout, r.stderr);
    shell.drain();
    assert!(shell.door.is_some() && shell.home.as_ref().is_some_and(|x| app::home::same_place(x.root(), Path::new(&h3))), "still in the home it was in; its door open");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_home_verbs_answer_by_the_credential_on_the_home_the_data_has_open() {
    if super::alone_in(module_path!(), "the_home_verbs_answer_by_the_credential_on_the_home_the_data_has_open") {
        return;
    }
    let root = scratch("homedata");
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("h"));
    let machine = app::home::machine_dir().expect("machine");
    let key = credentialed(&mut shell);
    drop(shell);
    let user = root.join("nobody");
    std::fs::create_dir_all(&user).expect("user");
    let m = machine.display().to_string();
    let h = home.display().to_string();
    let pass = [(zikaron_seal::credential::PASS_ENV, key.as_str())];
    let r = alone(&["network-choose", "--data", &m, "--name", app::deploy::CUSTOM], &user, &pass);
    assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"filled":false,"network":"custom","ok":true}"#), "{}", r.stderr);
    let old = root.join("旧账本");
    let n = fixture_copy(&old);
    let elsewhere = root.join("另一处");
    let pile = |home: &Path| app::home::Home::open(home).and_then(|x| x.ledger()).and_then(|l| l.pile()).map(|p| p.items.len()).unwrap_or(0);
    let r = alone(&["adopt", "--data", &m, "--dir", &old.display().to_string(), "--ledger", &elsewhere.display().to_string()], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_HOME_NOT_OPEN".to_string()), "a home this data does not have open: {}", r.stdout);
    assert_eq!(pile(&home), 0, "nothing adopted");
    let r = alone(&["adopt", "--data", &m, "--dir", &old.display().to_string(), "--ledger", &home.join("ledger").display().to_string()], &user, &pass);
    assert_eq!((r.exit, int(&r, "entries")), (0, n as u64), "{} / {}", r.stdout, r.stderr);
    assert_eq!(pile(&home), n);
    let node = super::rpc_node(on_chain);
    chained(&home, &node);
    let other = app::deploy::KNOWN.iter().find(|d| d.chain_id != 31337).expect("a row").name;
    let before = kept_bytes(&home);
    let r = alone(&["network-choose", "--data", &m, "--name", other], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_NETWORK_OTHER_CHAIN".to_string()), "{}", r.stdout);
    assert_eq!(kept_bytes(&home), before, "nothing written");
    let r = alone(&["home-measure", "--data", &m], &user, &pass);
    assert_eq!((r.exit, int(&r, "entries")), (0, n as u64), "{} / {}", r.stdout, r.stderr);
    let r = alone(&["home-cap", "--data", &m, "--bytes", "7000000"], &user, &pass);
    assert_eq!((r.exit, r.stdout.as_str()), (0, r#"{"bytes":7000000,"ok":true}"#), "{}", r.stderr);
    let r = alone(&["take-writer", "--data", &m], &user, &pass);
    assert_eq!((r.exit, r.word("mode"), placed(r.word("path"))), (0, "writer".to_string(), placed(&h)), "{} / {}", r.stdout, r.stderr);
    let mirrors = root.join("镜像");
    std::fs::create_dir_all(&mirrors).expect("mirrors");
    let r = alone(&["mirror-export", "--data", &m, "--out", &mirrors.display().to_string(), "--ledger", &h], &user, &pass);
    assert_eq!((r.exit, int(&r, "entries")), (0, n as u64), "past the exit gate: {} / {}", r.stdout, r.stderr);
    assert!(Path::new(&placed(r.word("path"))).starts_with(placed(&mirrors)), "{}", r.stdout);
    let held = zikaron_seal::writer::take(&home, &machine).expect("the writer lock");
    assert!(matches!(held.took, zikaron_seal::writer::Took::Writer));
    let before = settings_bytes(&home);
    for args in [vec!["home-cap", "--data", &m, "--bytes", "1"], vec!["take-writer", "--data", &m]] {
        let r = alone(&args, &user, &pass);
        assert_eq!((r.exit, r.reason()), (1, "E_HOME_HELD".to_string()), "{args:?}: {}", r.stdout);
    }
    assert_eq!(settings_bytes(&home), before, "nothing written while the desktop writes");
    drop(held);
    let moved = root.join("另一处家");
    let r = alone(&["home-change", "--data", &m, "--dir", &moved.display().to_string()], &user, &pass);
    let h2 = std::fs::canonicalize(&moved).map(|p| p.display().to_string()).unwrap_or_default();
    assert_eq!((r.exit, placed(r.word("path")), r.word("mode")), (0, placed(&h2), "writer".to_string()), "{} / {}", r.stdout, r.stderr);
    let to = root.join("搬到这里");
    let r = alone(&["home-move", "--data", &m, "--dir", &to.display().to_string()], &user, &pass);
    let h3 = std::fs::canonicalize(&to).map(|p| p.display().to_string()).unwrap_or_default();
    assert_eq!((r.exit, placed(r.word("path"))), (0, placed(&h3)), "waited out to its landing: {} / {}", r.stdout, r.stderr);
    let r = alone(&["home-move", "--data", &m, "--dir", &Path::new(&h3).join("里头").display().to_string()], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_INSIDE_HOME".to_string()), "{}", r.stdout);
    let r = alone(&["home-measure", "--data", &m], &user, &pass);
    assert_eq!(r.exit, 0, "the data opens the home it moved to: {}", r.stdout);
    for args in [vec!["home-cap", "--data", &m, "--bytes", "-1"], vec!["adopt", "--data", &m], vec!["adopt", "--home", &h3, "--data", &m, "--dir", &h3], vec!["mirror-export", "--home", &h3, "--out", &h3, "--ledger", &h3]] {
        alone(&args, &user, &pass).misused();
    }
    let _ = std::fs::remove_dir_all(&root);
}

fn ledger_anew(shell: &mut Shell, home: &Path, statement: Option<&str>) {
    let h = app::home::Home::open(home).expect("home");
    let _ = std::fs::remove_dir_all(h.dir(app::home::Slot::Ledger));
    let h = app::home::Home::open_or_create(home).expect("home again");
    app::restorex::clear(&h).expect("unmarked");
    shell.hydrate(&h).expect("reread");
    if let Some(s) = statement {
        answers!(apply(shell, Action::Genesis { statement: s.into() }), Applied::Genesised { .. });
    }
    app::restorex::write(&h, &app::restorex::State::Unfetched).expect("marked");
    shell.hydrate(&h).expect("reread");
}

#[test]
fn a_ledger_fetched_lands_whole_or_is_refused_unwritten() {
    if super::alone_in(module_path!(), "a_ledger_fetched_lands_whole_or_is_refused_unwritten") {
        return;
    }
    let root = scratch("fetch");
    let mut shell = boot();
    import(&mut shell, WORDS, "a");
    let home = shell.home.as_ref().map(|x| std::fs::canonicalize(x.root()).expect("home")).expect("a home");
    let h = home.display().to_string();
    assert!(shell.unfetched.is_some(), "an imported identity is marked to fetch");
    let machine = app::home::machine_dir().expect("machine");
    let user = user_pointing_at(&machine, &root);
    chained(&home, &super::rpc_node(on_chain));
    let hh = app::home::Home::open(&home).expect("home");
    app::restorex::clear(&hh).expect("unmarked");
    shell.hydrate(&hh).expect("reread");
    answers!(apply(&mut shell, Action::Genesis { statement: "另一台机器上的账".into() }), Applied::Genesised { .. });
    let backups = root.join("备份");
    let started = apply_settled(&mut shell, Action::ExportBackup { pin: PIN.into(), password: BACKUP_PASSWORD.into(), again: BACKUP_PASSWORD.into(), dir: backups.display().to_string() });
    assert!(matches!(started, Applied::Started(Kind::Backup)), "{started:?}");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while shell.tasks.in_flight(Kind::Backup) && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    shell.drain();
    let backup = files_under(&backups).into_iter().find(|p| p.is_file()).expect("a backup").display().to_string();
    let pw = owner_only(&root, "备份密码", &format!("{BACKUP_PASSWORD}\n"));
    let wrong = owner_only(&root, "错的密码", "not-the-backup-password\n");
    let ledger = |home: &Path| digests(&[&home.join("ledger")]);
    let pile = |home: &Path| app::home::Home::open(home).and_then(|x| x.ledger()).and_then(|l| l.pile()).map(|p| p.items.len()).unwrap_or(0);
    ledger_anew(&mut shell, &home, None);
    assert_eq!(pile(&home), 0);
    let r = through(&mut shell, &["ledger-fetch", "--home", &h, "--file", &backup, "--backup-password-file", &pw], &user);
    landed_whole(&r, 1, &h);
    assert_eq!(pile(&home), 1, "the ledger landed");
    shell.drain();
    assert!(shell.unfetched.is_none(), "checked against the chain: open for writing");
    let r = through(&mut shell, &["ledger-fetch", "--home", &h, "--file", &backup, "--backup-password-file", &pw], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_NOTHING_TO_FETCH".to_string()), "nothing marked to fetch now: {}", r.stdout);
    ledger_anew(&mut shell, &home, Some("这里自己的一本"));
    let mine = ledger(&home);
    let r = through(&mut shell, &["ledger-fetch", "--home", &h, "--file", &backup, "--backup-password-file", &pw], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_FETCH_CONFLICT".to_string()), "{}", r.stdout);
    assert!(r.word("detail").contains("here 1") && r.word("detail").contains("fetched 1"), "the counts named: {}", r.stdout);
    assert_eq!(ledger(&home), mine, "nothing written, nothing set aside");
    shell.drain();
    assert!(shell.fetch_conflict.is_some(), "the window's card and its way out stay as they are");
    let key = credentialed(&mut shell);
    drop(shell);
    let m = machine.display().to_string();
    let pass = [(zikaron_seal::credential::PASS_ENV, key.as_str())];
    let r = alone(&["ledger-fetch", "--data", &m, "--file", &backup, "--backup-password-file", &wrong], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_BACKUP_PASSWORD".to_string()), "{}", r.stdout);
    assert!(!r.stdout.contains("not-the-backup") && !r.stderr.contains("not-the-backup"), "the password is not said back");
    let r = alone(&["ledger-fetch", "--data", &m, "--file", &backup, "--backup-password-file", &pw], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_FETCH_CONFLICT".to_string()), "{}", r.stdout);
    assert_eq!(ledger(&home), mine, "by the credential too: nothing written");
    let r = alone(&["ledger-fetch", "--data", &m, "--file", &root.join("no-such-backup").display().to_string(), "--backup-password-file", &pw], &user, &pass);
    r.misused();
    assert!(r.stderr.starts_with("E_UNREADABLE"), "no backup there: as any file flag that names nothing: {}", r.stderr);
    assert_eq!(ledger(&home), mine);
    alone(&["ledger-fetch", "--data", &m, "--file", &backup], &user, &pass).misused();
    let mut shell = boot();
    ledger_anew(&mut shell, &home, None);
    drop(shell);
    let r = alone(&["ledger-fetch", "--data", &m, "--file", &backup, "--backup-password-file", &pw], &user, &pass);
    landed_whole(&r, 1, &h);
    assert_eq!(pile(&home), 1);
    let mut shell = boot();
    ledger_anew(&mut shell, &home, None);
    drop(shell);
    chained(&home, "http://127.0.0.1:1");
    let r = alone(&["ledger-fetch", "--data", &m, "--file", &backup, "--backup-password-file", &pw], &user, &pass);
    assert_eq!(r.exit, 4, "the chain did not answer: not answered: {} / {}", r.stdout, r.stderr);
    let _ = std::fs::remove_dir_all(&root);
}


fn receipts_node(included: std::sync::Arc<std::sync::atomic::AtomicBool>) -> super::send_gates::Node {
    use super::send_gates::{chain, first_param, node, Reply as Says, PLENTY};
    node(move |m, b| match m {
        "eth_getTransactionReceipt" if included.load(std::sync::atomic::Ordering::SeqCst) => Says::Result(format!(
            "{{\"blockHash\":\"0x{}\",\"blockNumber\":\"0x40\",\"logs\":[],\"status\":\"0x1\",\"transactionHash\":\"{}\"}}",
            "aa".repeat(32),
            first_param(b)
        )),
        _ => chain(m, b, PLENTY),
    })
}

fn head_id(home: &Path) -> String {
    app::ledgerx::head(&app::home::Home::open(home).expect("home")).expect("head").expect("an entry").1
}

fn hex32(b: &str) -> String {
    format!("0x{}", b.repeat(32))
}

#[test]
fn the_queue_verbs_answer_through_the_desktop() {
    if super::alone_in(module_path!(), "the_queue_verbs_answer_through_the_desktop") {
        return;
    }
    let root = scratch("queuedesk");
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("队列"));
    let machine = app::home::machine_dir().expect("machine");
    let user = user_pointing_at(&machine, &root);
    let h = home.display().to_string();
    let included = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let n = receipts_node(included.clone());
    answers!(apply_settled(&mut shell, Action::Genesis { statement: "上链队列".into() }), Applied::Genesised { .. });
    let genesis = head_id(&home);
    chained(&home, &n.url);
    shell.hydrate(&app::home::Home::open(&home).expect("home")).expect("reread");
    shell.send_backoff = Vec::new();
    shell.receipt_backoff = Vec::new();
    shell.anchor_wait = std::time::Duration::from_millis(300);
    let _ = apply_settled(&mut shell, Action::ReadIdentities);
    let r = through(&mut shell, &["queue-entry", "--home", &h, "--entry", &genesis], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_ALREADY_QUEUED".to_string()), "{}", r.stdout);
    let r = through(&mut shell, &["queue-entry", "--home", &h, "--entry", &hex32("00")], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_SUBJECT_MISSING".to_string()), "{}", r.stdout);
    let r = through(&mut shell, &["anchor-estimate", "--home", &h], &user);
    assert_eq!((r.exit, int(&r, "count")), (0, 1), "{} / {}", r.stdout, r.stderr);
    assert!(int(&r, "gas") > 0 && n.asked("eth_sendRawTransaction").is_empty(), "estimated, nothing sent: {}", r.stdout);
    for args in [vec!["anchor-resume", "--home", &h], vec!["anchor-bump", "--home", &h, "--tx", &genesis, "--cap", "1"]] {
        let r = through(&mut shell, &args, &user);
        assert_eq!((r.exit, r.reason()), (1, "E_NOTHING_OUT".to_string()), "{args:?}: {}", r.stdout);
    }
    match apply_settled(&mut shell, Action::EstimateGas { count: 1 }) {
        Applied::Gas { count: 1, .. } => {}
        other => panic!("estimated: {other:?}"),
    }
    assert_eq!(apply(&mut shell, Action::SendBatch { count: 1 }), Applied::Started(app::task::Kind::Anchor));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !shell.tasks.flying().is_empty() && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let raws = n.raws();
    assert_eq!(raws.len(), 1, "one batch out");
    let tx = super::send_gates::hash_of(&raws[0]);
    let r = through(&mut shell, &["anchor-resume", "--home", &h], &user);
    assert_eq!((r.exit, r.reason(), r.word("tx")), (4, "E_TX_NOT_YET".to_string(), tx.clone()), "waited on, as anchor answers: {}", r.stdout);
    let r = through(&mut shell, &["anchor-bump", "--home", &h, "--tx", &hex32("ee"), "--cap", "1"], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_TX_NOT_OUT".to_string()), "{}", r.stdout);
    assert_eq!(n.raws().len(), 1, "nothing broadcast");
    shell.anchor_wait = std::time::Duration::from_secs(2);
    assert_eq!(apply(&mut shell, Action::Resume), Applied::Resumed(Ok(())), "the desktop's own wait is out");
    let r = through(&mut shell, &["anchor-resume", "--home", &h], &user);
    assert_eq!((r.exit, r.reason(), r.word("tx")), (4, "E_TX_NOT_YET".to_string(), tx.clone()), "followed to the landing of the desktop's own wait, not refused as in flight: {}", r.stdout);
    assert_eq!(apply(&mut shell, Action::Resume), Applied::Resumed(Ok(())), "the desktop's own wait is out again");
    let lands = included.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        lands.store(true, std::sync::atomic::Ordering::SeqCst);
    });
    let r = through(&mut shell, &["anchor-bump", "--home", &h, "--tx", &tx, "--cap", "9007199254740991"], &user);
    assert_eq!((r.exit, r.word("tx"), r.member("blockNumber")), (0, tx.clone(), Some(Value::Int(64))), "the wait it followed found the batch included: answered as anchor answers, not resent: {} / {}", r.stdout, r.stderr);
    assert_eq!(n.raws().len(), 1, "nothing resent");
    let r = through(&mut shell, &["anchor-resume", "--home", &h], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_NOTHING_OUT".to_string()), "{}", r.stdout);
    let r = through(&mut shell, &["queue-entry", "--home", &h, "--entry", &genesis], &user);
    assert_eq!((r.exit, r.reason()), (1, "E_ALREADY_ANCHORED".to_string()), "{}", r.stdout);
    let r = through(&mut shell, &["reconcile", "--home", &h], &user);
    assert_eq!((r.exit, int(&r, "entries")), (0, 1), "{} / {}", r.stdout, r.stderr);
    assert!(!r.word("state").is_empty(), "{}", r.stdout);
    let r = through(&mut shell, &["self-check", "--home", &h], &user);
    assert!(r.exit == 0 && matches!(r.member("faces"), Some(Value::Arr(_))) && r.member("marks").is_some(), "{} / {}", r.stdout, r.stderr);
    let r = through(&mut shell, &["tail-check", "--home", &h], &user);
    assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
    let homes = rows_of(&r, "homes");
    assert!(homes.iter().any(|row| at(row, "role") == "author" && placed(at(row, "path")) == placed(&h)), "a row for the home of each role: {}", r.stdout);
    assert!(homes.iter().all(|row| !at(row, "state").is_empty() || !at(row, "reason").is_empty()), "each row says its state or its reason: {}", r.stdout);
    let came = shell.door.as_ref().map(|d| d.came()).unwrap_or(0);
    for args in [
        vec!["queue-entry", "--home", &h],
        vec!["queue-entry", "--home", &h, "--entry", "0x12"],
        vec!["anchor-bump", "--home", &h, "--tx", &tx],
        vec!["anchor-bump", "--home", &h, "--tx", "0xef", "--cap", "1"],
        vec!["anchor-bump", "--home", &h, "--tx", &tx, "--cap", "9007199254740992"],
        vec!["network-choose", "--home", &h, "--name", "nowhere"],
    ] {
        through(&mut shell, &args, &user).misused();
    }
    assert_eq!(shell.door.as_ref().map(|d| d.came()).unwrap_or(0), came, "a misuse never reaches the desktop");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_queue_verbs_answer_by_the_credential() {
    if super::alone_in(module_path!(), "the_queue_verbs_answer_by_the_credential") {
        return;
    }
    let root = scratch("queuedata");
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("队列"));
    let machine = app::home::machine_dir().expect("machine");
    let included = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let n = receipts_node(included.clone());
    answers!(apply_settled(&mut shell, Action::Genesis { statement: "上链队列".into() }), Applied::Genesised { .. });
    let genesis = head_id(&home);
    chained(&home, &n.url);
    let key = credentialed(&mut shell);
    drop(shell);
    let user = root.join("nobody");
    std::fs::create_dir_all(&user).expect("user");
    let m = machine.display().to_string();
    let h = home.display().to_string();
    let pass = [(zikaron_seal::credential::PASS_ENV, key.as_str())];
    let r = alone(&["anchor-estimate", "--data", &m], &user, &pass);
    assert_eq!((r.exit, int(&r, "count")), (0, 1), "{} / {}", r.stdout, r.stderr);
    let r = alone(&["queue-entry", "--data", &m, "--entry", &genesis], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_ALREADY_QUEUED".to_string()), "{}", r.stdout);
    let r = alone(&["reconcile", "--data", &m], &user, &pass);
    assert_eq!((r.exit, int(&r, "entries")), (0, 1), "{} / {}", r.stdout, r.stderr);
    let r = alone(&["self-check", "--data", &m], &user, &pass);
    assert!(r.exit == 0 && matches!(r.member("faces"), Some(Value::Arr(_))), "{} / {}", r.stdout, r.stderr);
    let r = alone(&["tail-check", "--data", &m], &user, &pass);
    assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
    assert!(rows_of(&r, "homes").iter().any(|row| at(row, "role") == "author" && placed(at(row, "path")) == placed(&h)), "{}", r.stdout);
    for args in [vec!["anchor-resume", "--data", &m], vec!["anchor-bump", "--data", &m, "--tx", &genesis, "--cap", "1"]] {
        let r = alone(&args, &user, &pass);
        assert_eq!((r.exit, r.reason()), (1, "E_NOTHING_OUT".to_string()), "{args:?}: {}", r.stdout);
    }
    let tx1 = hex32("5a");
    let (_, q) = app::queue::amend(&app::home::Home::open(&home).expect("home"), |q| q.mark(std::slice::from_ref(&genesis), app::queue::Step::Submitted { tx: tx1.clone(), chain: 31337, nonce: Some(5) })).expect("the batch out");
    assert_eq!(q.submitted().len(), 1, "one batch out");
    included.store(true, std::sync::atomic::Ordering::SeqCst);
    let r = alone(&["anchor-bump", "--data", &m, "--tx", &tx1, "--cap", "1"], &user, &pass);
    assert_eq!((r.exit, r.word("tx"), r.member("blockNumber")), (0, tx1.clone(), Some(Value::Int(64))), "the wait this process took up when it opened the home found it included: answered so, not resent: {} / {}", r.stdout, r.stderr);
    let r = alone(&["anchor-resume", "--data", &m], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_NOTHING_OUT".to_string()), "{}", r.stdout);
    let r = alone(&["queue-entry", "--data", &m, "--entry", &genesis], &user, &pass);
    assert_eq!((r.exit, r.reason()), (1, "E_ALREADY_ANCHORED".to_string()), "{}", r.stdout);
    let held = zikaron_seal::writer::take(&home, &machine).expect("the writer lock");
    assert!(matches!(held.took, zikaron_seal::writer::Took::Writer));
    let before = digests(&[&home]);
    for args in [vec!["queue-entry", "--data", &m, "--entry", &hex32("01")], vec!["tail-check", "--data", &m], vec!["anchor-bump", "--data", &m, "--tx", &tx1, "--cap", "1"]] {
        let r = alone(&args, &user, &pass);
        assert_eq!((r.exit, r.reason(), r.word("token")), (1, "E_HOME_HELD".to_string(), "HOME_HELD".to_string()), "{args:?}: the desktop is writing, named as the other verbs name it: {}", r.stdout);
    }
    assert_eq!(digests(&[&home]), before, "nothing written while the desktop writes");
    drop(held);
    for args in [vec!["queue-entry", "--data", &m, "--entry", "zz"], vec!["anchor-bump", "--data", &m, "--cap", "1"], vec!["anchor-bump", "--data", &m, "--tx", &tx1, "--cap", "-1"], vec!["self-check"]] {
        alone(&args, &user, &pass).misused();
    }
    assert!(n.asked("eth_sendRawTransaction").is_empty(), "nothing was ever broadcast");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_batch_out_is_waited_on_then_resent_higher_by_the_credential() {
    use super::send_gates::{chain, first_param, hash_of, node, Reply as Says, PLENTY};
    if super::alone_in(module_path!(), "a_batch_out_is_waited_on_then_resent_higher_by_the_credential") {
        return;
    }
    let root = scratch("bumpdata");
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("队列"));
    let machine = app::home::machine_dir().expect("machine");
    let (row, seat) = app::register::now_row_listed().expect("the register").expect("an identity");
    let me = row.address(seat).expect("a seated key").hex();
    let tx1 = hex32("5a");
    let resent: std::sync::Arc<std::sync::Mutex<Option<String>>> = std::sync::Arc::default();
    let (held_tx, sent_by) = (tx1.clone(), resent.clone());
    let n = node(move |m, b| match m {
        "eth_getTransactionByHash" if first_param(b) == held_tx => Says::Result(format!(
            "{{\"hash\":\"{held_tx}\",\"blockNumber\":null,\"from\":\"{me}\",\"to\":\"0x{}\",\"nonce\":\"0x5\",\"maxFeePerGas\":\"0x1\",\"maxPriorityFeePerGas\":\"0x1\",\"gas\":\"0xea60\",\"input\":\"0x\"}}",
            "11".repeat(20)
        )),
        "eth_sendRawTransaction" => {
            let h = hash_of(&first_param(b));
            *sent_by.lock().expect("sent") = Some(h.clone());
            Says::Result(format!("\"{h}\""))
        }
        "eth_getTransactionReceipt" => match sent_by.lock().expect("sent").clone() {
            Some(h) if first_param(b) == h => Says::Result(format!("{{\"blockHash\":\"0x{}\",\"blockNumber\":\"0x41\",\"logs\":[],\"status\":\"0x1\",\"transactionHash\":\"{h}\"}}", "aa".repeat(32))),
            _ => Says::Result("null".into()),
        },
        _ => chain(m, b, PLENTY),
    });
    answers!(apply_settled(&mut shell, Action::Genesis { statement: "卡住的一批".into() }), Applied::Genesised { .. });
    let genesis = head_id(&home);
    chained(&home, &n.url);
    let _ = app::queue::amend(&app::home::Home::open(&home).expect("home"), |q| q.mark(std::slice::from_ref(&genesis), app::queue::Step::Submitted { tx: tx1.clone(), chain: 31337, nonce: Some(5) })).expect("the batch out");
    let key = credentialed(&mut shell);
    drop(shell);
    let user = root.join("nobody");
    std::fs::create_dir_all(&user).expect("user");
    let m = machine.display().to_string();
    let pass = [(zikaron_seal::credential::PASS_ENV, key.as_str())];
    let r = alone(&["anchor-bump", "--data", &m, "--tx", &tx1, "--cap", "9007199254740991"], &user, &pass);
    let new = resent.lock().expect("sent").clone().unwrap_or_default();
    assert!(!new.is_empty() && new != tx1, "resent once, as a new transaction: {} / {}", r.stdout, r.stderr);
    assert_eq!((r.exit, r.word("tx"), r.member("blockNumber")), (0, new.clone(), Some(Value::Int(65))), "the new transaction, then as anchor answers: {} / {}", r.stdout, r.stderr);
    assert_eq!(n.raws().len(), 1, "one broadcast");
    let _ = std::fs::remove_dir_all(&root);
}

fn said_as(verb: &str, replies: &[Reply]) -> zikaron_cli::out::Answer {
    let r = replies.first().cloned().unwrap_or_else(|| panic!("{verb}: no answer"));
    zikaron_cli::desk::answer_of(r, verb, "")
}

fn reason_of(a: &zikaron_cli::out::Answer) -> (zikaron_cli::codes::Exit, String, String) {
    let w = |k: &str| a.value.member(k).and_then(|x| x.as_str()).unwrap_or_default().to_string();
    (a.exit, w("reason"), w("token"))
}

#[test]
fn the_queue_verbs_name_each_cause_on_the_road_they_take() {
    use super::send_gates::{chain, node, Reply as Says, PLENTY};
    use zikaron_cli::codes::Exit;
    if super::alone_in(module_path!(), "the_queue_verbs_name_each_cause_on_the_road_they_take") {
        return;
    }
    let root = scratch("queuecauses");
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("队列"));
    answers!(apply_settled(&mut shell, Action::Genesis { statement: "各因各名".into() }), Applied::Genesised { .. });
    let genesis = head_id(&home);
    let n = node(|m, b| chain(m, b, PLENTY));
    chained(&home, &n.url);
    shell.hydrate(&app::home::Home::open(&home).expect("home")).expect("reread");
    shell.reconciled = Some((zikaron::v2::tokens::Label::BrokenChain.as_str().to_string(), false, 1));
    let a = said_as("anchor-resume", &answered(&mut shell, Action::Resume).0);
    assert_eq!(reason_of(&a), (Exit::Denied, "E_READ_ONLY".to_string(), "BROKEN".to_string()), "a broken ledger cannot send now");
    shell.reconciled = None;
    let mut reader = boot();
    answers!(apply(&mut reader, Action::OpenHome { root: home.display().to_string() }), Applied::Homed { mode: app::lock::Mode::Reader, .. });
    let a = said_as("anchor-resume", &answered(&mut reader, Action::Resume).0);
    assert_eq!(reason_of(&a), (Exit::Denied, "E_READ_ONLY".to_string(), "READ_ONLY".to_string()), "another writes this home: it cannot send now");
    drop(reader);
    let anchor = shell.anchor.take();
    let a = said_as("anchor-estimate", &answered(&mut shell, Action::EstimateGas { count: 1 }).0);
    assert_eq!((reason_of(&a).0, reason_of(&a).1), (Exit::Denied, "E_KEYCHAIN_MISSING".to_string()), "no key: named");
    shell.anchor = anchor;
    let refusing = node(|m, b| match m {
        "eth_estimateGas" => Says::Error("{\"code\":3,\"message\":\"execution reverted\"}".into()),
        _ => chain(m, b, PLENTY),
    });
    shell.endpoints = vec![app::chainx::Endpoint::at(31337, refusing.url.clone())];
    let a = said_as("anchor-estimate", &answered(&mut shell, Action::EstimateGas { count: 1 }).0);
    let (exit, reason, _) = reason_of(&a);
    assert_eq!((exit, reason.as_str()), (Exit::Denied, "E_GAS_REFUSED"), "the node refusing the estimate, by its name: {:?}", a.value);
    assert!(refusing.raws().is_empty() && n.raws().is_empty(), "an estimate sends nothing");
    let h = app::home::Home::open(&home).expect("home");
    app::queue::amend(&h, |q| q.drop_ids(std::slice::from_ref(&genesis))).expect("out of the queue");
    shell.hydrate(&h).expect("reread");
    assert!(!shell.queue.has(&genesis));
    let file = h.dir(app::home::Slot::Settings).join(app::queue::FILE);
    let _ = std::fs::remove_file(&file);
    std::fs::create_dir_all(file.join("占位")).expect("the queue file's place taken by a folder");
    let tried = std::fs::write(&file, b"").expect_err("a folder holds the queue file's place");
    let said = if tried.kind() == std::io::ErrorKind::PermissionDenied { "E_DENIED" } else { "E_FAILED" };
    let a = said_as("queue-entry", &answered(&mut shell, Action::QueueEntry { id: genesis.clone() }).0);
    let (exit, reason, _) = reason_of(&a);
    assert_eq!((exit, reason.as_str()), (Exit::Denied, said), "the queue not written: refused by name, never answered as queued: {:?}", a.value);
    assert!(a.value.member("detail").and_then(|d| d.as_str()).is_some_and(|d| d.contains(app::queue::FILE)), "it names the place: {:?}", a.value);
    assert!(file.is_dir() && file.join("占位").is_dir(), "nothing written over it");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_home_that_cannot_wait_or_check_is_named_by_the_credential() {
    if super::alone_in(module_path!(), "a_home_that_cannot_wait_or_check_is_named_by_the_credential") {
        return;
    }
    let root = scratch("queuecannot");
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("队列"));
    let machine = app::home::machine_dir().expect("machine");
    answers!(apply_settled(&mut shell, Action::Genesis { statement: "等不成".into() }), Applied::Genesised { .. });
    let genesis = head_id(&home);
    chained(&home, "http://127.0.0.1:1");
    let key = credentialed(&mut shell);
    drop(shell);
    let user = root.join("nobody");
    std::fs::create_dir_all(&user).expect("user");
    let m = machine.display().to_string();
    let h = home.display().to_string();
    let pass = [(zikaron_seal::credential::PASS_ENV, key.as_str())];
    let r = alone(&["tail-check", "--data", &m], &user, &pass);
    assert_eq!((r.exit, r.reason()), (4, "E_UNCHECKED".to_string()), "its one home's chain not read: no success: {} / {}", r.stdout, r.stderr);
    let homes = rows_of(&r, "homes");
    assert!(homes.len() == 1 && placed(at(&homes[0], "path")) == placed(&h) && !at(&homes[0], "reason").is_empty() && !at(&homes[0], "detail").is_empty() && at(&homes[0], "state").is_empty(), "the row kept with its reason: {}", r.stdout);
    let hh = app::home::Home::open(&home).expect("home");
    let mut s = app::settings::Settings::read(&hh).expect("settings");
    super::nodes_on(&mut s, Vec::new());
    s.write(&hh).expect("no node");
    let tx1 = hex32("6b");
    let _ = app::queue::amend(&hh, |q| q.mark(std::slice::from_ref(&genesis), app::queue::Step::Submitted { tx: tx1.clone(), chain: 31337, nonce: Some(5) })).expect("the batch out");
    let r = alone(&["anchor-resume", "--data", &m], &user, &pass);
    assert_eq!((r.exit, r.reason()), (4, "E_NO_ENDPOINT".to_string()), "no node of that chain: {} / {}", r.stdout, r.stderr);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_check_with_no_home_open_is_refused_by_name() {
    use zikaron_cli::codes::Exit;
    if super::alone_in(module_path!(), "a_check_with_no_home_open_is_refused_by_name") {
        return;
    }
    let mut shell = boot();
    assert!(shell.home.is_none(), "no home opened");
    let refused = app::cli_local::filled(&shell, Action::SelfCheck).err().map(|f| app::door::refused(&f)).expect("refused before it starts");
    assert_eq!(reason_of(&zikaron_cli::desk::answer_of(refused, "self-check", "")), (Exit::Denied, "E_NO_HOME".to_string(), String::new()));
    let a = said_as("reconcile", &answered(&mut shell, Action::Reconcile).0);
    assert_eq!(reason_of(&a), (Exit::Denied, "E_NO_HOME".to_string(), String::new()));
}

fn what_is_in(dir: &Path) -> Vec<(std::path::PathBuf, String)> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        match std::fs::symlink_metadata(&p) {
            Ok(m) if m.is_symlink() => out.push((p.clone(), format!("link {:?}", std::fs::read_link(&p).ok()))),
            Ok(m) if m.is_dir() => {
                out.push((p.clone(), "folder".to_string()));
                out.extend(what_is_in(&p));
            }
            Ok(_) => out.push((p.clone(), format!("{:?}", std::fs::read(&p).ok()))),
            Err(_) => {}
        }
    }
    out.sort();
    out
}

fn asking_alone(name: &str, file: &Path) -> bool {
    let full = format!("{}::{name}", module_path!().split_once("::").map(|(_, m)| m).unwrap_or(module_path!()));
    if std::env::var(super::ALONE_CHILD).as_deref() == Ok(full.as_str()) {
        return false;
    }
    let out = std::process::Command::new(std::env::current_exe().expect("this test binary"))
        .args([full.as_str(), "--exact", "--nocapture", "--test-threads=1"])
        .env(super::ALONE_CHILD, &full)
        .env(app::own::ASKS_OUT, file)
        .output()
        .expect("the child runs");
    assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("1 passed"), "{full}\n{}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    true
}

fn asks_in(file: &Path) -> Vec<Value> {
    std::fs::read_to_string(file).unwrap_or_default().lines().map(|l| zikaron::json::parse(l.as_bytes()).expect("a JSON line")).collect()
}

fn asked_by(rows: &[Value]) -> Vec<u64> {
    let mut pids: Vec<u64> = rows.iter().filter_map(|r| r.member("pid").and_then(Value::as_int)).collect();
    pids.dedup();
    pids
}

#[test]
fn the_window_the_door_and_the_credential_each_write_the_questions_their_own_process_asks() {
    let file = std::env::temp_dir().join(format!("zklv-asks-window-{}.jsonl", std::process::id()));
    let _ = std::fs::remove_file(&file);
    if asking_alone("the_window_the_door_and_the_credential_each_write_the_questions_their_own_process_asks", &file) {
        let _ = std::fs::remove_file(&file);
        return;
    }
    let file = PathBuf::from(std::env::var_os(app::own::ASKS_OUT).expect("the window's own file"));
    let me = u64::from(std::process::id());
    let root = scratch("asks");
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("问链"));
    let machine = app::home::machine_dir().expect("machine");
    let n = receipts_node(std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)));
    answers!(apply_settled(&mut shell, Action::Genesis { statement: "逐问落档".into() }), Applied::Genesised { .. });
    chained(&home, &n.url);
    let h = home.display().to_string();
    answers!(apply(&mut shell, Action::OpenHome { root: h.clone() }), Applied::Homed { .. });
    let got = apply_settled(&mut shell, Action::EstimateGas { count: 1 });
    assert!(matches!(got, Applied::Gas { .. }), "{got:?}");
    let window = asks_in(&file);
    assert!(!window.is_empty(), "the window's questions are written");
    assert_eq!(asked_by(&window), vec![me], "by the window's process");
    let user = user_pointing_at(&machine, &root);
    let r = through(&mut shell, &["anchor-estimate", "--home", &h], &user);
    assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
    let door = asks_in(&file);
    assert!(door.len() > window.len(), "the door's questions are asked by the window and written in its file");
    assert_eq!(asked_by(&door), vec![me], "the command line, given no file, writes none");
    let key = credentialed(&mut shell);
    drop(shell);
    let cli_file = root.join("cli.jsonl");
    let nobody = root.join("nobody");
    std::fs::create_dir_all(&nobody).expect("user");
    let m = machine.display().to_string();
    let r = alone(&["anchor-estimate", "--data", &m], &nobody, &[(zikaron_seal::credential::PASS_ENV, key.as_str()), (app::own::ASKS_OUT, cli_file.to_str().expect("a path"))]);
    assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
    let cli = asks_in(&cli_file);
    assert!(!cli.is_empty(), "the credential's road writes the questions it asks");
    assert!(asked_by(&cli).iter().all(|p| *p != me), "in the command line's own file, by its own process");
    let node = zikaron::hexfmt::encode(&zikaron::cryptox::sha256(format!("{}/", n.url).as_bytes())).trim_start_matches("0x").to_string();
    assert!(door.iter().chain(&cli).all(|r| r.member("node").and_then(Value::as_str) == Some(node.as_str())), "each by the digest of the node address the settings give");
    assert_eq!(asks_in(&file).len(), door.len(), "the window's file takes none of the command line's");
}

fn node_that_may_be_down(up: std::sync::Arc<std::sync::atomic::AtomicBool>) -> super::send_gates::Node {
    use super::send_gates::{node, Reply as Says};
    node(move |m, _| match on_chain(m).filter(|_| up.load(std::sync::atomic::Ordering::SeqCst)) {
        Some(v) => Says::Result(v),
        None => Says::Close,
    })
}

fn flown(shell: &mut Shell, kind: Kind) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while (shell.tasks.in_flight(kind) || shell.tasks.in_flight(Kind::Keep)) && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    shell.drain();
}

fn backed_up(shell: &mut Shell, to: &Path) -> String {
    let started = apply_settled(shell, Action::ExportBackup { pin: PIN.into(), password: BACKUP_PASSWORD.into(), again: BACKUP_PASSWORD.into(), dir: to.display().to_string() });
    assert!(matches!(started, Applied::Started(Kind::Backup)), "{started:?}");
    flown(shell, Kind::Backup);
    files_under(to).into_iter().find(|p| p.is_file()).expect("a backup").display().to_string()
}

fn restored_here(shell: &mut Shell, backup: &str, how: app::action::RestoreHow) -> PathBuf {
    let got = apply_settled(shell, Action::RestoreBackup { path: backup.to_string(), password: BACKUP_PASSWORD.into(), how });
    assert!(matches!(got, Applied::BackupRestored(_)), "{got:?}");
    shell.drain();
    shell.home.as_ref().map(|x| std::fs::canonicalize(x.root()).expect("home")).expect("the restored home open")
}

fn pile_of(home: &Path) -> usize {
    app::home::Home::open(home).and_then(|x| x.ledger()).and_then(|l| l.pile()).map(|p| p.items.len()).unwrap_or(0)
}

fn a_note(shell: &mut Shell, home: &Path) -> Result<(), Option<app::fault::Known>> {
    match apply(shell, Action::Annotate { subject: head_id(home), note_md: "after the restore".into() }) {
        Applied::Trouble(f) => Err(f.which()),
        _ => Ok(()),
    }
}

#[test]
fn a_restored_ledger_is_written_on_no_road_before_its_end_is_checked_and_on_every_road_after() {
    if super::alone_in(module_path!(), "a_restored_ledger_is_written_on_no_road_before_its_end_is_checked_and_on_every_road_after") {
        return;
    }
    let root = scratch("restored");
    let up = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let node = node_that_may_be_down(up.clone());
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("h"));
    chained(&home, &node.url);
    shell.hydrate(&app::home::Home::open(&home).expect("home")).expect("reread");
    answers!(apply(&mut shell, Action::Genesis { statement: "一本账".into() }), Applied::Genesised { .. });
    let backup = backed_up(&mut shell, &root.join("备份"));
    let machine = app::home::machine_dir().expect("machine");
    let user = user_pointing_at(&machine, &root);
    let file = root.join("w.txt");
    std::fs::write(&file, b"a work").expect("a file");
    let f = file.display().to_string();
    let passcode = owner_only(&root, "passcode", PIN);
    up.store(false, std::sync::atomic::Ordering::SeqCst);
    let home = restored_here(&mut shell, &backup, app::action::RestoreHow::Settings { pin: PIN.into() });
    flown(&mut shell, Kind::Fetch);
    let (h, ledger) = (home.display().to_string(), home.join("ledger").display().to_string());
    assert_eq!(pile_of(&home), 1);
    let refused = |r: &Ran, road: &str| {
        assert_eq!((r.exit, r.reason(), r.word("token")), (1, "E_READ_ONLY".to_string(), "LEDGER_NOT_FETCHED".to_string()), "{road}: victim: one who restores an older backup, writes at a place the chain already holds, and cannot put it on chain: {} / {}", r.stdout, r.stderr);
        assert_eq!(pile_of(&home), 1, "{road}: nothing written");
    };
    assert_eq!(a_note(&mut shell, &home), Err(Some(app::fault::Known::LedgerNotFetched)), "in the window: refused by name");
    assert_eq!(pile_of(&home), 1, "in the window: nothing written");
    let through_the_desktop = ["history", "--home", h.as_str(), "--file", f.as_str(), "--note", "n"];
    refused(&through(&mut shell, &through_the_desktop, &user), "through the desktop");
    let key = credentialed(&mut shell);
    drop(shell);
    let pass = [(zikaron_seal::credential::PASS_ENV, key.as_str())];
    let by_credential = ["history", "--ledger", ledger.as_str(), "--file", f.as_str()];
    let by_passcode = ["history", "--ledger", ledger.as_str(), "--file", f.as_str(), "--passcode-file", passcode.as_str()];
    refused(&alone(&by_credential, &user, &pass), "by the credential");
    refused(&alone(&by_passcode, &user, &[]), "by the passcode file");
    let mut shell = boot();
    answers!(apply(&mut shell, Action::OpenHome { root: h.clone() }), Applied::Homed { .. });
    assert!(shell.unfetched.is_some(), "still marked, the desktop opened again");
    answers!(apply(&mut shell, Action::ReadIdentities), Applied::Identities(_));
    shell.tail_asked = Some(shell.book_mark);
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let (mut shell, started) = app::window::probe_pressed_reconcile(&ctx, shell, 1280.0, 900.0);
    assert_eq!(started, vec![Kind::Fetch], "the key beside the pause reads the chain; victim: one told to reconcile after the restore whose reconciling never lifts the pause");
    flown(&mut shell, Kind::Fetch);
    assert!(shell.unfetched.is_some(), "the node down: nothing checked, still paused");
    up.store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(matches!(apply(&mut shell, Action::CheckTail { every: false }), Applied::Started(Kind::Fetch)));
    flown(&mut shell, Kind::Fetch);
    assert!(shell.unfetched.is_none(), "every record on chain is in the ledger: writing is open");
    assert_eq!(a_note(&mut shell, &home), Ok(()), "in the window");
    answers!(apply(&mut shell, Action::CliAloneOff), Applied::CliAloneSet(None));
    shell.drain();
    let r = through(&mut shell, &through_the_desktop, &user);
    assert_eq!(r.exit, 0, "through the desktop: {} / {}", r.stdout, r.stderr);
    let key = credentialed(&mut shell);
    let pass = [(zikaron_seal::credential::PASS_ENV, key.as_str())];
    drop(shell);
    for (road, args, envs) in [("by the credential", &by_credential[..], &pass[..]), ("by the passcode file", &by_passcode[..], &[][..])] {
        let r = alone(args, &user, envs);
        assert_eq!(r.exit, 0, "{road}: {} / {}", r.stdout, r.stderr);
    }
    assert_eq!(pile_of(&home), 5, "one entry a road");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_restored_ledger_with_no_network_waits_for_one_and_is_checked_on_it() {
    if super::alone_in(module_path!(), "a_restored_ledger_with_no_network_waits_for_one_and_is_checked_on_it") {
        return;
    }
    let root = scratch("restorednonet");
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("h"));
    answers!(apply(&mut shell, Action::Genesis { statement: "没设网络的账".into() }), Applied::Genesised { .. });
    assert_eq!(settings_of(&home).chain_id(), None, "no network set");
    let backup = backed_up(&mut shell, &root.join("backups"));
    let home = restored_here(&mut shell, &backup, app::action::RestoreHow::Settings { pin: PIN.into() });
    assert_eq!(a_note(&mut shell, &home), Err(Some(app::fault::Known::LedgerNotFetched)), "victim: one who sets the network after writing on an older ledger");
    chained(&home, &super::rpc_node(on_chain));
    shell.hydrate(&app::home::Home::open(&home).expect("home")).expect("reread");
    assert!(shell.unfetched.is_some(), "a network set is not yet the check");
    assert!(matches!(apply(&mut shell, Action::CheckTail { every: false }), Applied::Started(Kind::Fetch)));
    flown(&mut shell, Kind::Fetch);
    assert_eq!(a_note(&mut shell, &home), Ok(()), "checked: open");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn old_data_set_aside_by_a_restore_is_said_with_the_restore_and_not_as_a_failure() {
    if super::alone_in(module_path!(), "old_data_set_aside_by_a_restore_is_said_with_the_restore_and_not_as_a_failure") {
        return;
    }
    let root = scratch("aside");
    let mut shell = boot();
    import(&mut shell, WORDS, "a");
    let hh = app::home::Home::open(shell.home.as_ref().expect("a home").root()).expect("home");
    app::restorex::clear(&hh).expect("unmarked");
    shell.hydrate(&hh).expect("reread");
    answers!(apply(&mut shell, Action::Genesis { statement: "旧的一本".into() }), Applied::Genesised { .. });
    let backup = backed_up(&mut shell, &root.join("backups"));
    apply(&mut shell, Action::Lock);
    shell.faults.clear();
    let _ = restored_here(&mut shell, &backup, app::action::RestoreHow::Locked { pin: "31415926".into(), again: "31415926".into() });
    let aside = app::home::machine_dir().expect("machine").join(app::local::SET_ASIDE);
    assert!(files_under(&aside).iter().any(|p| p.is_file()), "the old data was moved aside");
    let said: Vec<String> = shell.faults.iter().map(|f| f.said().to_string()).collect();
    assert!(!said.iter().any(|s| s.contains(app::fault::Known::LocalSetAside.as_str())), "victim: one who forgot the passcode, restored, and reads in red that a key is gone: {said:?}");
    assert_eq!(shell.set_aside, vec![aside.clone()], "where it went is kept");
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let done = app::backup::Restored { summary: app::backup::Summary::default(), aside: vec![aside.clone()] };
    let (shell, said, next) = app::window::probe_restored_said(&ctx, shell, &done, 1280.0, 900.0);
    assert!(said.starts_with(app::lang::t(app::lang::Key::SaidBackupRestored)) && next.contains(&aside.display().to_string()), "one message: restored, and where the old data went: {said} / {next}");
    let (_, page) = app::window::probe_alerts(&ctx, shell, Vec::new(), 1280.0, 900.0);
    assert!(page.count == 1 && page.texts.iter().any(|l| l.contains(&aside.display().to_string())), "and it stays on the alerts page: {:?}", page.texts);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_clean_up_by_the_credential_with_the_links_unread_removes_nothing() {
    if super::alone_in(module_path!(), "a_clean_up_by_the_credential_with_the_links_unread_removes_nothing") {
        return;
    }
    let root = scratch("cleanlinks");
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("h"));
    answers!(apply(&mut shell, Action::Genesis { statement: "一本账".into() }), Applied::Genesised { .. });
    let machine = app::home::machine_dir().expect("machine");
    let user = user_pointing_at(&machine, &root);
    let out = root.join("listed.zkit");
    let pile = app::home::Home::open(&home).and_then(|x| x.ledger()).and_then(|l| l.pile()).expect("the entries").items;
    let bundle = zikaron_glue::pack::Bundle { entries: pile, note: "n".into(), ..Default::default() };
    zikaron_glue::pack::export_as(&out, bundle, zikaron_glue::pack::Form::File).expect("a package");
    app::exports::record_plain(&out, app::exports::Kind::Kit).expect("on the exports list");
    let proofs = zikaron_glue::anchorproofs::beside(&out);
    std::fs::create_dir_all(&proofs).expect("the proofs folder");
    std::fs::write(proofs.join(zikaron_glue::anchorproofs::file_of(&[0x5a; 32])), b"{}").expect("a proof");
    let links = app::home::machine_dir().expect("machine").join(app::kitsindex::DIR).join(app::kitsindex::OVERRIDES);
    std::fs::write(&links, b"not a sealed file").expect("the links made unreadable");
    let key = credentialed(&mut shell);
    drop(shell);
    let ledger = home.join("ledger").display().to_string();
    let pass = [(zikaron_seal::credential::PASS_ENV, key.as_str())];
    let clean = ["clean", "--ledger", ledger.as_str(), "--yes", "yes"];
    let r = alone(&clean, &user, &pass);
    assert_eq!(r.exit, 1, "{} / {}", r.stdout, r.stderr);
    assert!(r.member("removed").is_none(), "{}", r.stdout);
    assert!(out.exists() && proofs.exists(), "victim: one answered that the clean-up failed whose packages are gone: {}", r.stdout);
    std::fs::remove_file(&links).expect("the links put right");
    let r = alone(&clean, &user, &pass);
    let kinds: Vec<String> = rows_of(&r, "removed").iter().filter_map(|x| x.member("kind").and_then(|k| k.as_str().map(str::to_string))).collect();
    assert_eq!((r.exit, kinds), (0, vec!["kit".to_string(), "proofs".to_string()]), "one the index never held, its proofs with it: {}", r.stdout);
    assert!(!out.exists() && !proofs.exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_package_exported_by_the_credential_where_another_was_moved_away_takes_none_of_its_link() {
    if super::alone_in(module_path!(), "a_package_exported_by_the_credential_where_another_was_moved_away_takes_none_of_its_link") {
        return;
    }
    let root = scratch("handlink");
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("h"));
    let node = super::send_gates::node(|m, _| {
        use super::send_gates::Reply;
        match m {
            "eth_chainId" => Reply::Result("\"0x7a69\"".into()),
            "eth_blockNumber" => Reply::Result("\"0x10\"".into()),
            "eth_getBlockByNumber" => Reply::Result(format!("{{\"number\":\"0x10\",\"hash\":\"0x{}\",\"timestamp\":\"0x66e00000\",\"baseFeePerGas\":\"0x1\"}}", "ab".repeat(32))),
            "eth_getLogs" => Reply::Result("[]".into()),
            _ => Reply::Result("null".into()),
        }
    });
    let url = node.url.clone();
    shell.commit_settings(|s| s.put_write(31337, app::key::Address([0x11; 20]), 0, vec![url])).expect("a chain");
    answers!(apply(&mut shell, Action::Genesis { statement: "一本账".into() }), Applied::Genesised { .. });
    let machine = app::home::machine_dir().expect("machine");
    let user = user_pointing_at(&machine, &root);
    let key = credentialed(&mut shell);
    let ledger = home.join("ledger").display().to_string();
    let pass = [(zikaron_seal::credential::PASS_ENV, key.as_str())];
    let out = std::fs::canonicalize(&root).expect("root").join("k.zkit");
    let place = app::home::plain_path(out.clone()).display().to_string();
    let export = |note: &str| {
        let r = alone(&["kit-export", "--ledger", ledger.as_str(), "--out", place.as_str(), "--originals", "none", "--note", note], &user, &pass);
        assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
        let rows = app::kitsindex::read(&machine).expect("the index").unwrap_or_default();
        rows.into_iter().find(|x| x.path == place).unwrap_or_else(|| panic!("listed: {}", r.stdout))
    };
    let first = export("the first");
    answers!(apply(&mut shell, Action::SetKitLink { path: place.clone(), link: "https://hand.example/old/".into() }), Applied::KitLinked { .. });
    std::fs::rename(&out, root.join("moved.zkit")).expect("moved away by hand");
    let second = export("another");
    assert_ne!(first.id, second.id);
    assert_eq!(second.link, None, "victim: one who follows the new row's link and fetches the old package");
    let links = app::local::read(&machine.join(app::kitsindex::DIR).join(app::kitsindex::OVERRIDES), app::local::Doc::KitLinks).expect("the links").unwrap_or_default();
    assert!(!String::from_utf8_lossy(&links).contains("hand.example"), "void with its package, by this way too: {}", String::from_utf8_lossy(&links));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_home_another_machine_wrote_taken_over_is_written_on_no_road_before_its_end_is_checked() {
    if super::alone_in(module_path!(), "a_home_another_machine_wrote_taken_over_is_written_on_no_road_before_its_end_is_checked") {
        return;
    }
    let root = scratch("takenover");
    let up = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let node = node_that_may_be_down(up.clone());
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("h"));
    chained(&home, &node.url);
    let hh = app::home::Home::open(&home).expect("home");
    shell.hydrate(&hh).expect("reread");
    answers!(apply(&mut shell, Action::Genesis { statement: "一本账".into() }), Applied::Genesised { .. });
    let machine = app::home::machine_dir().expect("machine");
    let user = user_pointing_at(&machine, &root);
    let file = root.join("w.txt");
    std::fs::write(&file, b"a work").expect("a file");
    let f = file.display().to_string();
    let passcode = owner_only(&root, "passcode", PIN);
    let (m, h, ledger) = (machine.display().to_string(), home.display().to_string(), home.join("ledger").display().to_string());
    let elsewhere = || std::fs::write(app::lock::mark_path(&hh), format!("{}\n", "ab".repeat(16))).expect("another machine's mark");
    let refused = |r: &Ran, road: &str| {
        assert_eq!((r.exit, r.reason(), r.word("token")), (1, "E_READ_ONLY".to_string(), "LEDGER_NOT_FETCHED".to_string()), "{road}: victim: one who copies the data folder to a new machine, writes where the old one has written since, and cannot put it on chain: {} / {}", r.stdout, r.stderr);
        assert_eq!(pile_of(&home), 1, "{road}: nothing written");
    };
    elsewhere();
    shell.lock = None;
    answers!(apply(&mut shell, Action::OpenHome { root: h.clone() }), Applied::Homed { mode: app::lock::Mode::OtherMachine, .. });
    assert!(shell.unfetched.is_none(), "read only until taken over, nothing marked");
    answers!(apply(&mut shell, Action::TakeWriter), Applied::Homed { mode: app::lock::Mode::Writer, .. });
    flown(&mut shell, Kind::Fetch);
    assert_eq!(a_note(&mut shell, &home), Err(Some(app::fault::Known::LedgerNotFetched)), "in the window: refused by name");
    assert_eq!(pile_of(&home), 1, "in the window: nothing written");
    let through_the_desktop = ["history", "--home", h.as_str(), "--file", f.as_str(), "--note", "n"];
    refused(&through(&mut shell, &through_the_desktop, &user), "through the desktop");
    let key = credentialed(&mut shell);
    drop(shell);
    let pass = [(zikaron_seal::credential::PASS_ENV, key.as_str())];
    let by_credential = ["history", "--ledger", ledger.as_str(), "--file", f.as_str()];
    let by_passcode = ["history", "--ledger", ledger.as_str(), "--file", f.as_str(), "--passcode-file", passcode.as_str()];
    refused(&alone(&by_credential, &user, &pass), "by the credential");
    refused(&alone(&by_passcode, &user, &[]), "by the passcode file");

    app::restorex::clear(&hh).expect("as a home never taken over");
    elsewhere();
    let r = alone(&["take-writer", "--data", &m], &user, &pass);
    assert_eq!((r.exit, r.word("mode")), (0, "writer".to_string()), "{} / {}", r.stdout, r.stderr);
    refused(&alone(&by_credential, &user, &pass), "taken over by the credential, then written by it");
    up.store(true, std::sync::atomic::Ordering::SeqCst);
    let r = alone(&["tail-check", "--data", &m], &user, &pass);
    assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
    let r = alone(&by_credential, &user, &pass);
    assert_eq!(r.exit, 0, "checked by the credential, then written by it: {} / {}", r.stdout, r.stderr);

    app::restorex::write(&hh, &app::restorex::State::lacking(&["cd".repeat(32)])).expect("the chain found newer");
    elsewhere();
    let r = alone(&["take-writer", "--data", &m], &user, &pass);
    assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
    assert!(matches!(app::restorex::read(&hh), Ok(Some(app::restorex::State::NewerElsewhere { missing: 1, .. }))), "one already found behind the chain stays so said");

    app::restorex::write(&hh, &app::restorex::State::Unfetched).expect("not checked");
    let mut shell = boot();
    elsewhere();
    answers!(apply(&mut shell, Action::OpenHome { root: h.clone() }), Applied::Homed { .. });
    answers!(apply(&mut shell, Action::ReadIdentities), Applied::Identities(_));
    app::restorex::clear(&hh).expect("as a home never taken over");
    shell.unfetched = None;
    answers!(apply(&mut shell, Action::TakeWriter), Applied::Homed { .. });
    assert!(shell.unfetched.is_some() && shell.tasks.in_flight(Kind::Fetch), "taken over with the network there: checked at once, nothing to press");
    flown(&mut shell, Kind::Fetch);
    assert_eq!(a_note(&mut shell, &home), Ok(()), "every record on chain is in the ledger: open");
    assert_eq!(pile_of(&home), 3);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_ledger_adopted_in_place_is_written_only_once_checked_and_one_adding_nothing_changes_nothing() {
    if super::alone_in(module_path!(), "a_ledger_adopted_in_place_is_written_only_once_checked_and_one_adding_nothing_changes_nothing") {
        return;
    }
    let root = scratch("adoptedcheck");
    let up = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let node = node_that_may_be_down(up.clone());
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("h"));
    chained(&home, &node.url);
    let hh = app::home::Home::open(&home).expect("home");
    shell.hydrate(&hh).expect("reread");
    answers!(apply(&mut shell, Action::Genesis { statement: "一本账".into() }), Applied::Genesised { .. });
    let old = root.join("明文账本");
    let plain = zikaron_store::LedgerDir::open_or_create(&old).expect("a plain ledger");
    for b in hh.ledger().and_then(|l| l.pile()).expect("its entries").items {
        let id = zikaron::hexfmt::encode(&zikaron_glue::book::entry_id(&b));
        plain.append(&zikaron_store::EntryName::parse(id.trim_start_matches("0x")).expect("a name"), &b).expect("written");
    }
    let second = root.join("另一处家");
    answers!(apply(&mut shell, Action::ChangeHome { root: second.display().to_string() }), Applied::Homed { .. });
    let home = std::fs::canonicalize(&second).expect("home");
    chained(&home, &node.url);
    let hh = app::home::Home::open(&home).expect("home");
    shell.hydrate(&hh).expect("reread");
    answers!(apply(&mut shell, Action::ReadIdentities), Applied::Identities(_));
    let n = 1;
    let adopt = |shell: &mut Shell| answers!(apply(shell, Action::Adopt { dir: old.display().to_string() }), Applied::AdoptedInPlace { .. });
    let empty = root.join("empty");
    std::fs::create_dir_all(&empty).expect("empty");
    assert!(matches!(apply(&mut shell, Action::Adopt { dir: empty.display().to_string() }), Applied::Trouble(_)));
    assert!(shell.unfetched.is_none() && app::restorex::read(&hh).expect("reads").is_none(), "refused: nothing marked");
    adopt(&mut shell);
    flown(&mut shell, Kind::Fetch);
    assert_eq!(pile_of(&home), n);
    assert_eq!(a_note(&mut shell, &home), Err(Some(app::fault::Known::LedgerNotFetched)), "victim: one who takes in an older copy of a ledger written elsewhere since, and writes where the chain already holds an entry");
    up.store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(matches!(apply(&mut shell, Action::CheckTail { every: false }), Applied::Started(Kind::Fetch)));
    flown(&mut shell, Kind::Fetch);
    assert!(shell.unfetched.is_none(), "checked: open");
    adopt(&mut shell);
    assert!(shell.unfetched.is_none(), "the same ledger taken in again adds nothing: still open");
    let third = root.join("第三处家");
    answers!(apply(&mut shell, Action::ChangeHome { root: third.display().to_string() }), Applied::Homed { .. });
    let home = std::fs::canonicalize(&third).expect("home");
    chained(&home, &node.url);
    let hh = app::home::Home::open(&home).expect("home");
    let genesis = zikaron_glue::book::entry_id(&zikaron_store::LedgerDir::open(&old).and_then(|l| l.survey()).expect("the plain ledger").items[0]);
    app::restorex::write(&hh, &app::restorex::State::lacking(&[zikaron::hexfmt::encode(&genesis).trim_start_matches("0x").to_string()])).expect("the chain found newer");
    shell.hydrate(&hh).expect("reread");
    adopt(&mut shell);
    assert!(shell.tasks.in_flight(Kind::Fetch), "what it lacked taken in: checked again at once; victim: one told to fetch the ledger who does and stays paused");
    flown(&mut shell, Kind::Fetch);
    assert!(shell.unfetched.is_none() && app::restorex::read(&hh).expect("reads").is_none(), "and open, in the window and on disk");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_copied_home_changed_to_and_taken_over_in_the_window_opens_once_checked_with_no_restart() {
    if super::alone_in(module_path!(), "a_copied_home_changed_to_and_taken_over_in_the_window_opens_once_checked_with_no_restart") {
        return;
    }
    let root = scratch("changedto");
    let node = node_that_may_be_down(std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)));
    let mut shell = boot();
    homed(&mut shell, &root.join("h"));
    answers!(apply(&mut shell, Action::ReadIdentities), Applied::Identities(_));
    let copied = root.join("copied");
    drop(app::home::Home::open_or_create(&copied).expect("a home"));
    chained(&copied, &node.url);
    std::fs::write(app::lock::mark_path(&app::home::Home::open(&copied).expect("home")), format!("{}\n", "ab".repeat(16))).expect("another machine's mark");
    answers!(apply(&mut shell, Action::ChangeHome { root: copied.display().to_string() }), Applied::Homed { mode: app::lock::Mode::OtherMachine, .. });
    answers!(apply(&mut shell, Action::TakeWriter), Applied::Homed { mode: app::lock::Mode::Writer, .. });
    assert!(shell.unfetched.is_some(), "taken over: not yet checked");
    flown(&mut shell, Kind::Fetch);
    assert!(shell.unfetched.is_none(), "victim: one who points the app at the copied folder, takes over the writing, and stays paused until the app is started again: {:?}", shell.faults);
    let moved = root.join("moved");
    answers!(apply(&mut shell, Action::MigrateHome { to: moved.display().to_string() }), Applied::Started(Kind::Migrate));
    flown(&mut shell, Kind::Migrate);
    let at = |s: &Shell| s.identities.as_ref().and_then(|r| r.now()).and_then(|(r, seat)| r.home(seat)).map(|p| std::fs::canonicalize(p).expect("there"));
    assert_eq!(at(&shell), Some(std::fs::canonicalize(&moved).expect("moved")), "moved: the identity in hand is at the new place too");
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn a_home_opened_by_another_spelling_of_its_path_is_the_same_home_when_its_check_lands() {
    if super::alone_in(module_path!(), "a_home_opened_by_another_spelling_of_its_path_is_the_same_home_when_its_check_lands") {
        return;
    }
    let root = scratch("spelling");
    let node = node_that_may_be_down(std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)));
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("h"));
    chained(&home, &node.url);
    shell.hydrate(&app::home::Home::open(&home).expect("home")).expect("reread");
    answers!(apply(&mut shell, Action::Genesis { statement: "一本账".into() }), Applied::Genesised { .. });
    answers!(apply(&mut shell, Action::ReadIdentities), Applied::Identities(_));
    app::restorex::write(&app::home::Home::open(&home).expect("home"), &app::restorex::State::Unfetched).expect("as a restore leaves it");
    let link = root.join("link");
    std::os::unix::fs::symlink(&root, &link).expect("a link to the folder that holds it");
    answers!(apply(&mut shell, Action::ChangeHome { root: link.join("h").display().to_string() }), Applied::Homed { mode: app::lock::Mode::Writer, .. });
    let register = app::register::now_row_listed().expect("the register").and_then(|(r, s)| r.home(s)).expect("its home");
    let hand = shell.home.as_ref().expect("a home").root().to_path_buf();
    assert!(hand != register && app::home::same_place(&hand, &register), "two spellings of one home: {} and {}", hand.display(), register.display());
    assert!(shell.unfetched.is_some());
    let _ = apply(&mut shell, Action::CheckTail { every: false });
    flown(&mut shell, Kind::Fetch);
    assert!(app::restorex::read(&app::home::Home::open(&home).expect("home")).expect("reads").is_none(), "lifted on disk");
    assert!(shell.unfetched.is_none(), "and in hand; victim: one whose data folder is reached through a link, who restores, is checked, and stays paused");
    assert_eq!(a_note(&mut shell, &home), Ok(()));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_record_whose_original_is_not_in_the_package_is_named_on_every_road() {
    if super::alone_in(module_path!(), "a_record_whose_original_is_not_in_the_package_is_named_on_every_road") {
        return;
    }
    let root = scratch("bare");
    let up = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let node = node_that_may_be_down(up);
    let mut shell = boot();
    let home = homed(&mut shell, &root.join("h"));
    chained(&home, &node.url);
    shell.hydrate(&app::home::Home::open(&home).expect("home")).expect("reread");
    answers!(apply(&mut shell, Action::Genesis { statement: "一本账".into() }), Applied::Genesised { .. });
    let machine = app::home::machine_dir().expect("machine");
    let user = user_pointing_at(&machine, &root);
    let folder = root.join("田野 笔记");
    std::fs::create_dir_all(folder.join("day")).expect("a folder");
    std::fs::write(folder.join("day").join("1.txt"), b"first day").expect("a file");
    let (kept, lost) = (root.join("kept.txt"), root.join("春夜.txt"));
    std::fs::write(&kept, b"kept here").expect("a file");
    std::fs::write(&lost, "春夜".as_bytes()).expect("a file");
    let mut ids = Vec::new();
    for (source, p) in [(app::anchorx::Source::File, &kept), (app::anchorx::Source::File, &lost), (app::anchorx::Source::Dir, &folder)] {
        let _ = apply_settled(&mut shell, Action::TakeContent { source, path: p.display().to_string() });
        let _ = apply_settled(&mut shell, Action::RecordWork { note_md: p.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), files: Vec::new(), for_: None });
        let items = app::home::Home::open(&home).expect("home").ledger().expect("ledger").pile().expect("pile").items;
        let last = items.iter().filter_map(|b| zikaron_glue::book::check(b).ok()).filter(|e| e.kind == zikaron_glue::book::Kind::History).max_by_key(|e| e.seq).expect("a record");
        ids.push((last.id_hex(), zikaron_glue::recordcheck::work_of(last.kind, &last.body).expect("its work")));
    }
    let rows: Vec<app::recordsx::Row> = app::recordsx::read(&machine).expect("the index").into_iter().filter(|r| r.id == ids[0].0).collect();
    assert_eq!(rows.len(), 1, "one place kept by this machine; the other two as a ledger adopted or signed elsewhere brings them");
    app::local::put(&machine.join(app::recordsx::DIR), app::recordsx::FILE, app::local::Doc::Records, &zikaron_seal::records::render(&rows)).expect("the index");
    let (work_lost, work_folder) = (ids[1].1.clone(), ids[2].1.clone());

    let (h, ledger) = (home.display().to_string(), home.join("ledger").display().to_string());
    let list = |r: &Ran, k: &str| -> Vec<String> {
        assert_eq!(r.exit, 0, "{} / {}", r.stdout, r.stderr);
        let mut out: Vec<String> = rows_of(r, k).iter().filter_map(|v| v.as_str().map(str::to_string)).collect();
        out.sort();
        out
    };
    let sorted = |xs: &[&str]| {
        let mut out: Vec<String> = xs.iter().map(|x| x.to_string()).collect();
        out.sort();
        out
    };
    let mut n = 0;
    let mut place = || {
        n += 1;
        root.join(format!("k{n}.zkit")).display().to_string()
    };
    let missing = |kit: &str| -> Vec<String> {
        let r = alone(&["kit-verify", "--kit", kit], &user, &[]);
        let mut out: Vec<String> = rows_of(&r, "records").iter().filter(|x| x.member("original").and_then(Value::as_str) == Some("missing")).filter_map(|x| x.member("content").and_then(Value::as_str).map(str::to_string)).collect();
        out.sort();
        out
    };
    let both = sorted(&[&work_lost, &work_folder]);

    let at = place();
    let r = through(&mut shell, &["kit-export", "--home", &h, "--out", &at], &user);
    assert_eq!((list(&r, "originals"), list(&r, "leftOut")), (vec!["kept.txt".to_string()], both.clone()), "through the desktop; victim: an author who takes the package for whole");
    assert_eq!(missing(&at), both, "as the one it is given to reads it");
    let r = through(&mut shell, &["kit-export", "--home", &h, "--out", &place(), "--originals", "none"], &user);
    assert!(list(&r, "originals").is_empty() && list(&r, "leftOut").is_empty(), "none asked for: none told of: {}", r.stdout);
    let r = through(&mut shell, &["kit-export", "--home", &h, "--out", &place(), "--leave-out", &ids[0].0], &user);
    assert_eq!((list(&r, "originals"), list(&r, "leftOut")), (Vec::new(), both.clone()), "one left out by its asker is not told of");

    let _ = apply(&mut shell, Action::ReadLedger);
    flown(&mut shell, Kind::Ledger);
    let mut pressed = |attach: &[&Path], leave_out: Vec<String>| {
        let attach = attach.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n");
        let started = apply(&mut shell, Action::ExportKit { from: String::new(), to: String::new(), ids: String::new(), attach, note: String::new(), out: place(), form: "file".into(), recipient: String::new(), recipient_key: String::new(), originals: app::kitx::ORIGINALS_LISTED.into(), companion: false, since: String::new(), until: String::new(), leave_out });
        assert_eq!(started, Applied::Started(Kind::Kit));
        flown(&mut shell, Kind::Kit);
        match shell.kit.clone() {
            Some(d @ app::task::Done::Kit { .. }) => {
                let said = app::shown::said::landed(&d, &app::shown::said::Ctx { shell: &shell, word: None, label: "", deleted: None, landing: None, quiet_wait: false }).map(|l| l.text).unwrap_or_default();
                let app::task::Done::Kit { mut bare, .. } = d else { unreachable!() };
                bare.sort_by(|a, b| a.work.cmp(&b.work));
                (bare.into_iter().map(|b| b.work).collect::<Vec<_>>(), said)
            }
            other => panic!("{other:?}"),
        }
    };
    let (bare, said) = pressed(&[&kept], Vec::new());
    assert_eq!(bare, both, "on the export page");
    assert!(said.contains("春夜") && said.contains("#2") && said.contains("#3"), "the records named to the one who pressed: {said}");
    assert_eq!(pressed(&[&kept, &lost, &folder], Vec::new()).0, Vec::<String>::new(), "added under Attachments, the folder too");
    assert_eq!(pressed(&[&lost, &folder], vec![ids[0].0.clone()]).0, Vec::<String>::new(), "one taken off the list by hand is not told of");

    let gone = sorted(&[&zikaron_os::plain_path(kept.clone()).display().to_string(), &work_lost, &work_folder]);
    let away = root.join("away.txt");
    std::fs::rename(&kept, &away).expect("moved away");
    let r = through(&mut shell, &["kit-export", "--home", &h, "--out", &place()], &user);
    assert_eq!(list(&r, "leftOut"), gone, "a place kept that holds it no more: the place, once");
    std::fs::rename(&away, &kept).expect("and back");

    let key = credentialed(&mut shell);
    let pass = [(zikaron_seal::credential::PASS_ENV, key.as_str())];
    let at = place();
    let r = alone(&["kit-export", "--ledger", &ledger, "--out", &at], &user, &pass);
    assert_eq!((list(&r, "originals"), list(&r, "leftOut")), (vec!["kept.txt".to_string()], both.clone()), "with the credential");
    assert_eq!(missing(&at), both);
    let given = format!("spring.txt={}", lost.display());
    let r = alone(&["kit-export", "--ledger", &ledger, "--out", &place(), "--file", &given], &user, &pass);
    assert_eq!(list(&r, "leftOut"), sorted(&[&work_folder]), "one given by hand is in the package");
    let r = alone(&["kit-export", "--ledger", &ledger, "--out", &place(), "--originals", "none"], &user, &pass);
    assert!(list(&r, "originals").is_empty() && list(&r, "leftOut").is_empty(), "none asked for: none told of: {}", r.stdout);
    std::fs::remove_file(&kept).expect("moved away");
    let r = alone(&["kit-export", "--ledger", &ledger, "--out", &place()], &user, &pass);
    assert_eq!(list(&r, "leftOut"), gone);
    let _ = std::fs::remove_dir_all(&root);
}
