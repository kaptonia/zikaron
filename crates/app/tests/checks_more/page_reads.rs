use app::action::{apply, Action, Applied};
use app::nav::{tab, Place, Section, View};
use app::shell::Shell;
use app::task::Kind;
use std::collections::BTreeSet;
use zikaron_ui::egui;

const READS: [Kind; 7] = [Kind::Ledger, Kind::Grants, Kind::Held, Kind::Persona, Kind::FaceBooks, Kind::Archive, Kind::BridgeRead];

fn settle(shell: &mut Shell) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    shell.drain();
    while !shell.tasks.flying().is_empty() && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    shell.drain();
}

fn opened(root: &std::path::Path, role: app::roles::Role) -> Shell {
    let ctx = egui::Context::default();
    let mut shell = Shell::boot(zikaron_ui::skin::dress(&ctx));
    shell.reread_vault();
    super::seated(&mut shell, root);
    assert!(matches!(apply(&mut shell, Action::OpenHome { root: root.display().to_string() }), Applied::Homed { .. }));
    settle(&mut shell);
    shell.settings.role = role;
    shell
}

fn started(shell: &Shell, before: &[u64]) -> BTreeSet<&'static str> {
    READS.iter().zip(before).filter(|(k, n)| shell.tasks.starts(**k) > **n).map(|(k, _)| k.as_str()).collect()
}

fn marks(shell: &Shell) -> Vec<u64> {
    READS.iter().map(|k| shell.tasks.starts(*k)).collect()
}

#[test]
fn a_page_asks_for_the_same_readings_in_the_window_and_on_a_phone() {
    use app::roles::Role;
    if super::alone_in(module_path!(), "a_page_asks_for_the_same_readings_in_the_window_and_on_a_phone") {
        return;
    }
    super::vault_open();
    zikaron_net::set_choice(zikaron_net::Choice::Off);
    let base = std::env::temp_dir().join(format!("zk-page-reads-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let pages: [(&str, Role, &[Place]); 11] = [
        ("home", Role::Author, &[Place::Home]),
        ("home", Role::Grantee, &[Place::Home]),
        ("works", Role::Author, &[Place::View(View::Works, tab::WORKS_ALL)]),
        ("ledger", Role::Author, &[Place::View(View::Log, 0)]),
        ("alerts", Role::Author, &[Place::View(View::Alerts, 0)]),
        ("grants", Role::Author, &[Place::View(View::Grants, tab::GRANTS_LIST)]),
        ("held", Role::Grantee, &[Place::View(View::MyGrants, 0)]),
        ("kit", Role::Author, &[Place::View(View::Works, tab::WORKS_KIT)]),
        ("persona", Role::Author, &[Place::View(View::Persona, 0)]),
        ("verify", Role::Author, &[Place::View(View::Verify, tab::VERIFY_CHECK)]),
        ("settings", Role::Author, &[Place::Settings(Section::Data), Place::Settings(Section::Network)]),
    ];
    let mut asked = BTreeSet::new();
    for (i, (page, role, places)) in pages.into_iter().enumerate() {
        let root = base.join(i.to_string()).join("home");
        let mut window = BTreeSet::new();
        for place in places {
            let shell = opened(&root, role);
            let before = marks(&shell);
            let ctx = egui::Context::default();
            zikaron_ui::skin::dress(&ctx);
            let (mut shell, _) = app::window::probe_face(&ctx, shell, *place, 1180.0, 760.0);
            window.extend(started(&shell, &before));
            settle(&mut shell);
        }
        let mut shell = opened(&root, role);
        let before = marks(&shell);
        for a in app::turn::due(&mut shell, page) {
            let _ = apply(&mut shell, a);
        }
        let phone = started(&shell, &before);
        settle(&mut shell);
        assert_eq!(phone, window, "{page} as {role:?}");
        asked.extend(phone);
    }
    assert!(asked.len() >= 5, "the pages between them ask for the ledger, the grants, what is held and more: {asked:?}");
    let _ = std::fs::remove_dir_all(&base);
}

fn every_page(shell: &Shell, open: &str) -> Vec<(&'static str, String)> {
    use app::shown;
    let range = || (String::new(), String::new());
    let off = BTreeSet::new();
    let pages = vec![
        ("vault", shown::gate::out(shell, false, false)),
        ("wizard", shown::wizard::out(shell, &shown::wizard::View { step: Some(1), checking: true, network: None })),
        ("home", shown::home::out(shell)),
        ("alerts", shown::alerts::out(shell)),
        ("works", shown::works::out(shell, &shown::works::View { query: "", range: range(), open, files: &[] })),
        ("ledger", shown::ledger::out(shell, &shown::ledger::View { query: "", range: range(), filter: 0, open, files: &[], now: 0.0 })),
        ("grants", shown::grants::out(shell, &shown::grants::View { query: "", range: range(), open, form: None })),
        ("held", shown::held::out(shell, &shown::held::View { query: "", range: range(), by_issuer: false, open, upstream: "" })),
        ("verify", shown::verify::out(shell, &shown::verify::View { open })),
        (
            "kit",
            shown::kit::out(
                shell,
                &shown::kit::View { ids: "", from: "", to: "", picked: &[open.to_string()], trouble: None, originals: None, admit: None, withdrawn: &[], off: &off, attach: "", names: &[], addressed: false, recipient: "", recipient_key: "" },
            ),
        ),
        ("persona", shown::persona::out(shell, 0)),
        ("settings", shown::settings::out(shell)),
        ("send", shown::send::out(shell, &shown::send::View { count: None, follow: None, upgrading: false, walked: false, revoke: None })),
    ];
    pages.into_iter().map(|(n, v)| (n, String::from_utf8(zikaron::json::canon_bytes(&v)).expect("text"))).collect()
}

#[test]
fn no_page_says_a_passcode_a_phrase_or_a_key() {
    if super::alone_in(module_path!(), "no_page_says_a_passcode_a_phrase_or_a_key") {
        return;
    }
    super::vault_open();
    zikaron_net::set_choice(zikaron_net::Choice::Off);
    let base = std::env::temp_dir().join(format!("zk-page-says-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let raw = [0x5a_u8; 32];
    let own = app::key::Secret::take(raw).expect("a key of the test's own");
    app::register::change(|reg| app::identity::add_existing(reg, &own, app::roles::Role::Author, false, "")).expect("an identity");
    let mut shell = opened(&base.join("home"), app::roles::Role::Author);
    let _ = apply(&mut shell, Action::NewIdentity);
    settle(&mut shell);
    let words: Vec<String> = shell.new_words.as_ref().expect("twelve new words wait to be checked").words().iter().map(|w| w.expose().to_string()).collect();
    assert_eq!(words.len(), 12);
    let key = zikaron::hexfmt::encode(&raw);
    let address = shell.anchor.expect("an address").hex();
    let mut said = 0;
    for (page, text) in every_page(&shell, "0x00") {
        said += usize::from(text.contains(&address));
        assert!(text.starts_with('{') && text.len() > 20, "{page}: {text}");
        let low = text.to_ascii_lowercase();
        assert!(!low.contains(key.trim_start_matches("0x")), "{page} says the key");
        for two in words.windows(2) {
            assert!(!low.contains(&format!("{} {}", two[0], two[1])), "{page} says the phrase");
        }
        let said: Vec<&str> = low.split('"').collect();
        assert!(words.iter().filter(|w| said.contains(&w.as_str())).count() < 3, "{page} says the phrase word by word");
    }
    assert!(said > 1, "the pages do say whose they are");
    let _ = std::fs::remove_dir_all(&base);
}
