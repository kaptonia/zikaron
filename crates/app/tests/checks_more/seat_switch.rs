use app::action::{apply, apply_settled, Action, Applied};
use app::roles::Role;
use app::task::Kind;

fn drain_until_still(shell: &mut app::shell::Shell) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while shell.tasks.in_flight(Kind::Seat) && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    shell.drain();
}

fn home_elsewhere(id: &str, seat: Role, home: &std::path::Path) -> (std::path::PathBuf, String) {
    let elsewhere = home.with_extension("elsewhere");
    std::fs::write(&elsewhere, b"not a home").expect("a file where the home is said to be");
    let was = app::register::change_listed(|reg| {
        let row = reg.rows.iter_mut().find(|r| r.id == id).expect("the row");
        let at = match seat {
            Role::Author => &mut row.author_home,
            Role::Grantee => &mut row.grantee_home,
        };
        Ok(std::mem::replace(at, elsewhere.display().to_string()))
    })
    .expect("the register written")
    .expect("a register");
    (elsewhere, was)
}

fn home_back(id: &str, seat: Role, elsewhere: &std::path::Path, was: String) {
    app::register::change_listed(|reg| {
        let row = reg.rows.iter_mut().find(|r| r.id == id).expect("the row");
        match seat {
            Role::Author => row.author_home = was,
            Role::Grantee => row.grantee_home = was,
        }
        Ok(())
    })
    .expect("the register written");
    std::fs::remove_file(elsewhere).expect("gone");
}

fn register_seat() -> Option<Role> {
    app::register::read().ok().flatten().and_then(|r| r.current.map(|(_, s)| s))
}

#[test]
fn a_seat_switch_runs_in_the_background_and_the_last_press_stands() {
    if super::alone_in(module_path!(), "a_seat_switch_runs_in_the_background_and_the_last_press_stands") {
        return;
    }
    super::vault_open();
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let words = app::action::ImportForm::Words("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about".to_string().into());
    let started = apply(&mut shell, Action::ImportIdentity { form: words, seat: Role::Author, label: "a".into(), network: app::deploy::CUSTOM.into() });
    assert!(!matches!(started, Applied::Trouble(_)), "{started:?}");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while shell.tasks.in_flight(Kind::Vault) && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    shell.drain();
    assert_eq!((register_seat(), shell.settings.role), (Some(Role::Author), Role::Author));
    let home_before = shell.home.as_ref().map(|h| h.root().to_path_buf());
    answers!({ let to = shell.other_role(); apply(&mut shell, Action::SwitchRole { to }) }, Applied::Started(Kind::Seat));
    assert_eq!((shell.seat_wish, shell.settings.role), (Some(Role::Grantee), Role::Author), "the control moves, the shell stays until it lands");
    assert_eq!(shell.home.as_ref().map(|h| h.root().to_path_buf()), home_before, "no home opened on the window's thread");
    drain_until_still(&mut shell);
    assert_eq!((register_seat(), shell.settings.role, shell.seat_wish), (Some(Role::Grantee), Role::Grantee, None), "landed on the grantee seat");
    assert_ne!(shell.home.as_ref().map(|h| h.root().to_path_buf()), home_before, "in the other seat's home");
    answers!({ let to = shell.other_role(); apply(&mut shell, Action::SwitchRole { to }) }, Applied::Started(Kind::Seat));
    answers!({ let to = shell.other_role(); apply(&mut shell, Action::SwitchRole { to }) }, Applied::Started(Kind::Seat));
    assert_eq!(shell.seat_wish, Some(Role::Grantee), "the second press turned the wish round");
    drain_until_still(&mut shell);
    assert_eq!((register_seat(), shell.settings.role, shell.seat_wish), (Some(Role::Grantee), Role::Grantee, None), "the last press stands");
    let (id, author_home) = app::register::read().ok().flatten().and_then(|r| r.now().and_then(|(row, _)| Some((row.id.clone(), row.home(Role::Author)?)))).expect("the author seat's home");
    let (elsewhere, was) = home_elsewhere(&id, Role::Author, &author_home);
    answers!({ let to = shell.other_role(); apply_settled(&mut shell, Action::SwitchRole { to }) }, Applied::Trouble(_));
    assert_eq!((register_seat(), shell.settings.role, shell.seat_wish), (Some(Role::Grantee), Role::Grantee, None), "the register put back, the control on the seat it was");
    assert!(author_home.is_dir(), "the home just left is not touched");
    home_back(&id, Role::Author, &elsewhere, was);
}

fn register_now() -> Option<(String, Role)> {
    app::register::read().ok().flatten().and_then(|r| r.current.clone())
}

fn import_words(shell: &mut app::shell::Shell, words: &str, label: &str) -> String {
    let before: Vec<String> = app::register::read().ok().flatten().map(|r| r.rows.iter().map(|x| x.id.clone()).collect()).unwrap_or_default();
    let form = app::action::ImportForm::Words(words.to_string().into());
    let started = apply(shell, Action::ImportIdentity { form, seat: Role::Author, label: label.into(), network: app::deploy::CUSTOM.into() });
    assert!(!matches!(started, Applied::Trouble(_)), "{label}: {started:?}");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while shell.tasks.in_flight(Kind::Vault) && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    shell.drain();
    app::register::read().ok().flatten().and_then(|r| r.rows.iter().map(|x| x.id.clone()).find(|id| !before.contains(id))).unwrap_or_else(|| panic!("{label}: no row added"))
}

#[test]
fn an_identity_switch_runs_in_the_background_and_the_last_asked_stands() {
    if super::alone_in(module_path!(), "an_identity_switch_runs_in_the_background_and_the_last_asked_stands") {
        return;
    }
    super::vault_open();
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let a = import_words(&mut shell, "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about", "a");
    let b = import_words(&mut shell, "legal winner thank year wave sausage worth useful legal winner thank yellow", "b");
    let c = import_words(&mut shell, "letter advice cage absurd amount doctor acoustic avoid letter advice cage above", "c");
    assert_eq!(register_now(), Some((c.clone(), Role::Author)), "the last imported is current");
    let home_before = shell.home.as_ref().map(|h| h.root().to_path_buf());
    answers!(apply(&mut shell, Action::SwitchIdentity { id: a.clone() }), Applied::Started(Kind::Seat));
    assert_eq!(shell.home.as_ref().map(|h| h.root().to_path_buf()), home_before, "no home opened on the window's thread");
    drain_until_still(&mut shell);
    assert_eq!(register_now(), Some((a.clone(), Role::Author)), "landed on the identity asked for");
    assert_ne!(shell.home.as_ref().map(|h| h.root().to_path_buf()), home_before, "in its home");
    answers!(apply(&mut shell, Action::SwitchIdentity { id: b.clone() }), Applied::Started(Kind::Seat));
    answers!(apply(&mut shell, Action::SwitchIdentity { id: c.clone() }), Applied::Started(Kind::Seat));
    assert_eq!(shell.identity_wish.as_deref(), Some(c.as_str()), "the second asked is wished");
    drain_until_still(&mut shell);
    assert_eq!((register_now(), shell.identity_wish.clone()), (Some((c.clone(), Role::Author)), None), "the last asked stands");
    answers!(apply_settled(&mut shell, Action::SwitchIdentity { id: b.clone() }), Applied::IdentitySwitched { .. });
    assert_eq!(register_now(), Some((b.clone(), Role::Author)));
    let a_home = app::register::read().ok().flatten().and_then(|r| r.find(&a).and_then(|row| row.home(Role::Author))).expect("a's home");
    let (elsewhere, was) = home_elsewhere(&a, Role::Author, &a_home);
    let home_b = shell.home.as_ref().map(|h| h.root().to_path_buf());
    answers!(apply_settled(&mut shell, Action::SwitchIdentity { id: a.clone() }), Applied::Trouble(_));
    assert_eq!((register_now(), shell.home.as_ref().map(|h| h.root().to_path_buf())), (Some((b.clone(), Role::Author)), home_b), "the register put back on the identity it named, the shell where it was");
    assert!(a_home.is_dir(), "the home left before is not touched");
    home_back(&a, Role::Author, &elsewhere, was);
}
