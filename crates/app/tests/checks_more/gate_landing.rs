use app::action::{apply, Action, Applied};

fn settled(shell: &mut app::shell::Shell, k: app::task::Kind) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while shell.tasks.in_flight(k) && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    shell.drain();
}

fn pin() -> app::secret::Secret {
    app::secret::Secret::from(String::from("27618394"))
}

#[test]
fn checking_the_passcode_opens_nothing() {
    if super::alone_in(module_path!(), "checking_the_passcode_opens_nothing") {
        return;
    }
    super::vault_open();
    app::keybox::lock();
    assert!(app::keybox::check_pin("27618394").is_ok(), "the right passcode");
    assert!(matches!(app::keybox::state(), Ok(app::keybox::State::Locked { .. })), "still locked: {:?}", app::keybox::state());
    let before = app::keybox::tries_left().expect("tries");
    let wrong = app::keybox::check_pin("00000000").expect_err("a wrong passcode");
    assert_eq!(wrong.which(), Some(app::fault::Known::PinWrong));
    assert_eq!(app::keybox::tries_left().expect("tries"), before - 1, "one try spent");
    assert!(app::keybox::check_pin("27618394").is_ok());
    assert_eq!(app::keybox::tries_left().expect("tries"), before, "cleared by the right one");
    assert!(matches!(app::keybox::state(), Ok(app::keybox::State::Locked { .. })), "and still locked");
}

#[test]
fn a_passcode_action_whose_vault_locks_meanwhile_is_not_done() {
    if super::alone_in(module_path!(), "a_passcode_action_whose_vault_locks_meanwhile_is_not_done") {
        return;
    }
    super::vault_open();
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    answers!(apply(&mut shell, Action::NewIdentity), Applied::FreshWords);
    let (list, picks) = shell.new_words.as_ref().map(|f| (f.words(), f.picks)).expect("fresh words");
    let answers: Vec<(usize, app::secret::Secret)> = picks.iter().map(|i| (*i, list[*i].clone())).collect();
    apply(&mut shell, Action::ConfirmIdentity { answers, label: "gate".into(), network: app::deploy::CUSTOM.into() });
    settled(&mut shell, app::task::Kind::Vault);
    answers!(apply(&mut shell, Action::RevealWords { pin: pin() }), Applied::Started(app::task::Kind::Vault));
    apply(&mut shell, Action::Lock);
    let faults = shell.faults.len();
    settled(&mut shell, app::task::Kind::Vault);
    assert!(shell.words.is_none(), "nothing shown");
    assert!(!shell.unlocked(), "the vault stays locked");
    assert!(matches!(app::keybox::state(), Ok(app::keybox::State::Locked { .. })), "on disk too: {:?}", app::keybox::state());
    assert_eq!(shell.faults.get(faults..).and_then(|f| f.last()).and_then(|f| f.which()), Some(app::fault::Known::Locked), "refused as locked");
    apply(&mut shell, Action::Unlock { pin: pin() });
    settled(&mut shell, app::task::Kind::Vault);
    apply(&mut shell, Action::RevealWords { pin: pin() });
    settled(&mut shell, app::task::Kind::Vault);
    assert_eq!(shell.words.as_ref().map(|w| w.len()), Some(12), "shown on an open vault");
}

#[test]
fn a_backup_that_fails_anywhere_in_its_task_is_recorded() {
    if super::alone_in(module_path!(), "a_backup_that_fails_anywhere_in_its_task_is_recorded") {
        return;
    }
    super::vault_open();
    let base = std::env::temp_dir().join(format!("zk-backup-fails-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).expect("base");
    std::fs::write(base.join("a-file"), b"in the way").expect("a file");
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let _ = app::machine::update(|m| m.backup_failed = None);
    let password = || app::secret::Secret::from(String::from("a backup password long enough"));
    let dir = base.join("a-file").join("backups").display().to_string();
    apply(&mut shell, Action::ExportBackup { pin: pin(), password: password(), again: password(), dir });
    settled(&mut shell, app::task::Kind::Vault);
    settled(&mut shell, app::task::Kind::Backup);
    assert!(app::machine::read().expect("machine settings").backup_failed.is_some(), "recorded");
    let _ = app::machine::update(|m| m.backup_failed = None);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn a_backup_picked_anew_leaves_the_last_ones_failure_behind() {
    if super::alone_in(module_path!(), "a_backup_picked_anew_leaves_the_last_ones_failure_behind") {
        return;
    }
    super::vault_open();
    let ctx = zikaron_ui::egui::Context::default();
    let shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let wrong = app::fault::Fault::known(app::fault::Known::BackupPassword, String::new());
    let (_, got) = app::window::probe_backup_repick(&ctx, shell, &wrong, "/backups/two.zikaron", 1280.0, 900.0);
    assert_eq!(got.len(), 2);
    for r in got {
        assert!(r.shown, "{}: the failure of the one tried is on its card", r.sheet);
        assert_eq!(r.path, "/backups/two.zikaron", "{}", r.sheet);
        assert!(!r.after, "{}: victim: one who picks another backup and reads the last one's failure as this one's", r.sheet);
        assert!(!r.reopened, "{}: nor on the card opened again", r.sheet);
    }
}

struct Writing {
    end: std::sync::mpsc::Sender<()>,
}

fn write_under_way(shell: &mut app::shell::Shell) -> Writing {
    let (end, ended) = std::sync::mpsc::channel::<()>();
    let started = shell.tasks.spawn(app::task::Kind::Record, move || {
        let _ = ended.recv();
        Err(app::fault::Fault::known(app::fault::Known::Unreachable, "the write this test holds".to_string()))
    });
    assert_eq!(started, app::task::Spawned::Started);
    Writing { end }
}

impl Writing {
    fn ends(self, shell: &mut app::shell::Shell) {
        let _ = self.end.send(());
        settled(shell, app::task::Kind::Record);
        let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while shell.tasks.flying().into_iter().any(|k| k.writes_local()) && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(10));
            shell.drain();
        }
        let left: Vec<_> = shell.tasks.flying().into_iter().filter(|k| k.writes_local()).collect();
        assert!(left.is_empty(), "every write has landed: {left:?}, {} times", shell.tasks.landings(app::task::Kind::Keep));
    }
}

struct AtTheVault {
    done: std::sync::mpsc::Receiver<bool>,
    land: std::sync::mpsc::Sender<()>,
}

fn at_the_vault(shell: &mut app::shell::Shell, work: impl FnOnce() -> Result<app::task::Vault, app::fault::Fault> + Send + 'static) -> AtTheVault {
    let ((said, done), (land, landing)) = (std::sync::mpsc::channel::<bool>(), std::sync::mpsc::channel::<()>());
    let started = shell.tasks.spawn(app::task::Kind::Vault, move || {
        let got = work();
        let _ = said.send(got.is_ok());
        let _ = landing.recv();
        got.map(app::task::Done::Vault)
    });
    assert_eq!(started, app::task::Spawned::Started);
    AtTheVault { done, land }
}

impl AtTheVault {
    fn worked(&self) -> bool {
        self.done.recv().expect("the vault answers")
    }

    fn lands(self, shell: &mut app::shell::Shell) {
        let _ = self.land.send(());
        settled(shell, app::task::Kind::Vault);
        assert!(shell.vault_said.take().is_some(), "the vault's answer has landed");
    }
}

const NEXT_PIN: &str = "59372846";

fn open_shell() -> app::shell::Shell {
    super::vault_open();
    let shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&zikaron_ui::egui::Context::default()));
    assert!(shell.unlocked(), "open to begin with");
    shell
}

fn wiped(shell: &app::shell::Shell, form: &str) {
    assert!(!shell.unlocked(), "{form}: the window stays locked");
    assert!(app::keybox::local_key().is_err(), "{form}: the master key is out of memory");
}

#[test]
fn a_lock_waiting_for_a_write_is_called_off_by_the_passcode_typed_after_it() {
    if super::alone_in(module_path!(), "a_lock_waiting_for_a_write_is_called_off_by_the_passcode_typed_after_it") {
        return;
    }
    let mut shell = open_shell();
    for write_first in [true, false] {
        let writing = write_under_way(&mut shell);
        answers!(apply(&mut shell, Action::Lock), Applied::LockedUp);
        assert!(!shell.unlocked(), "locked to look at while the write ends");
        assert!(app::keybox::local_key().is_ok(), "the write under way keeps the key it needs");
        let vault = at_the_vault(&mut shell, || app::keybox::unlock("27618394").map(|_| app::task::Vault::Opened));
        assert!(vault.worked(), "the right passcode");
        if write_first {
            writing.ends(&mut shell);
            vault.lands(&mut shell);
        } else {
            vault.lands(&mut shell);
            writing.ends(&mut shell);
        }
        assert!(shell.unlocked(), "victim: a person who types the right passcode as the last write ends is left at the lock (write first: {write_first})");
        assert!(app::keybox::local_key().is_ok(), "and the key is there (write first: {write_first})");
    }
}

#[test]
fn a_passcode_changed_under_a_lock_leaves_it_locked() {
    if super::alone_in(module_path!(), "a_passcode_changed_under_a_lock_leaves_it_locked") {
        return;
    }
    let mut shell = open_shell();
    let mut pins = ["27618394", NEXT_PIN];
    let mut opened = Vec::new();
    for form in ["changed, landed, write ends", "changed, write ends, landed", "write ends, changed, landed", "no write"] {
        let [old, new] = pins;
        let writing = (form != "no write").then(|| write_under_way(&mut shell));
        let (go, going) = std::sync::mpsc::channel::<()>();
        let vault = at_the_vault(&mut shell, move || {
            let _ = going.recv();
            app::keybox::change_pin(old, new).map(|_| app::task::Vault::Changed)
        });
        answers!(apply(&mut shell, Action::Lock), Applied::LockedUp);
        match (form, writing) {
            ("changed, landed, write ends", Some(w)) => {
                let _ = go.send(());
                assert!(vault.worked());
                vault.lands(&mut shell);
                w.ends(&mut shell);
            }
            ("changed, write ends, landed", Some(w)) => {
                let _ = go.send(());
                assert!(vault.worked());
                w.ends(&mut shell);
                vault.lands(&mut shell);
            }
            (_, w) => {
                if let Some(w) = w {
                    w.ends(&mut shell);
                }
                let _ = go.send(());
                assert!(vault.worked());
                vault.lands(&mut shell);
            }
        }
        if shell.unlocked() || app::keybox::local_key().is_ok() {
            opened.push(form);
        }
        pins.swap(0, 1);
        app::keybox::lock();
        shell.reread_vault();
        answers!(app::action::apply_settled(&mut shell, Action::Unlock { pin: new.into() }), Applied::Unlocked);
    }
    assert!(opened.is_empty(), "victim: a person who locks the app while the passcode change counts and walks away from it open: {opened:?}");
}

#[test]
fn a_lock_nobody_calls_off_falls_when_the_write_ends() {
    if super::alone_in(module_path!(), "a_lock_nobody_calls_off_falls_when_the_write_ends") {
        return;
    }
    let mut shell = open_shell();
    let writing = write_under_way(&mut shell);
    answers!(apply(&mut shell, Action::Lock), Applied::LockedUp);
    writing.ends(&mut shell);
    wiped(&shell, "nobody at the gate");
    answers!(app::action::apply_settled(&mut shell, Action::Unlock { pin: pin() }), Applied::Unlocked);
    let writing = write_under_way(&mut shell);
    answers!(apply(&mut shell, Action::Lock), Applied::LockedUp);
    let wrong = app::action::apply_settled(&mut shell, Action::Unlock { pin: "00000000".into() });
    assert!(matches!(&wrong, Applied::Trouble(f) if f.which() == Some(app::fault::Known::PinWrong)), "{wrong:?}");
    assert!(app::keybox::local_key().is_ok(), "the write under way still has its key");
    writing.ends(&mut shell);
    wiped(&shell, "a wrong passcode");
}
