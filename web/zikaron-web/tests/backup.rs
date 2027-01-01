mod common;

use app::roles::Role;
use common::*;
use std::path::PathBuf;
use zikaron::json::Value;

fn desk() -> PathBuf {
    let machine = std::env::temp_dir().join(format!("zk-web-backup-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&machine);
    std::fs::create_dir_all(&machine).expect("a machine folder");
    app::places::set(app::places::Places { key_account: app::places::ACCOUNT.to_string(), machine_dir: Some(machine.clone()), user_home: None });
    machine
}

#[test]
fn a_backup_made_in_a_page_opens_on_a_desktop_and_a_desktops_in_a_page() {
    let _one = fast();
    let mut p = Page::fresh();
    let words = p.made().join(" ");
    let id = p.text("zk", "identity");
    let made = p.backed_up();
    assert_eq!(p.state("backup-file"), "backup");
    assert_eq!(p.backup(), (Some(p.now_ms / 1000), 0));
    let genesis = {
        let who = zikaron_web::who::Who::read(&zikaron_web::Shelf::new(p.kept.clone(), random), 1).expect("read").expect("who");
        who.items[0].clone()
    };

    zikaron_vault::keybox::lock();
    let machine = desk();
    let at = machine.join("from-a-page.zikaron");
    std::fs::write(&at, &made).expect("written");
    app::keybox::set_pin(OTHER_PIN).expect("a passcode of the desktop's own");
    let restored = app::backup::restore(&at, PASSWORD, app::backup::From::FirstRun).unwrap_or_else(|f| panic!("victim: one whose page is gone and whose backup the desktop refuses: {f:?}"));
    assert_eq!((restored.summary.identities, restored.summary.entries), (1, 1));
    let reg = app::register::read().expect("the register").expect("listed");
    let row = reg.rows[0].clone();
    assert_eq!((row.id.as_str(), reg.rows.len()), (id.as_str(), 1));
    assert_eq!(row.network.as_ref().map(|n| n.name().to_string()), Some("mainnet".into()));
    let home = app::home::Home::open(&row.home(Role::Author).expect("a home")).expect("opens");
    assert_eq!(home.ledger().expect("a ledger").pile().expect("reads").items, vec![genesis.clone()], "the same entry, byte for byte");
    let seed = app::keybox::get(&app::places::seed_slot(&id)).expect("the vault").expect("the words");
    assert_eq!(app::cryptx::phrase_of(seed.as_slice().try_into().expect("sixteen bytes")), words);
    assert_eq!(app::keybox::primary().expect("primary").map(|(i, _)| i), Some(id.clone()));
    assert!(app::restorex::read(&home).expect("the mark").is_some(), "the desktop checks the chain before it writes");
    assert!(app::backup::peek(&at, "another password").is_err());

    let back = app::backup::export(&machine, PASSWORD, NOW + 60).expect("the desktop's own backup");
    let bytes = std::fs::read(&back.path).expect("its bytes");
    app::keybox::lock();

    let mut q = Page::fresh();
    assert_eq!(q.open("import-file"), "import-file");
    q.pick("pick-backup", "zikaron-backup-2026-12-31.zikaron", bytes);
    assert_eq!(q.state("import-file"), "import-file.picked");
    q.act("PeekBackup", r#"{"password":"not this one"}"#);
    assert_eq!(q.state("import-file"), "import-file.bad-pass");
    q.act("PeekBackup", &format!(r#"{{"password":"{PASSWORD}"}}"#));
    assert_eq!((q.state("import-file").as_str(), q.text("import-file", "address"), q.int("import-file", "entries")), ("import-file.opened", id.clone(), Some(1)));
    assert!(q.kept.is_empty(), "nothing is stored before the passcode");
    q.open("import-pin");
    assert_eq!(q.text("import-pin", "way"), "file");
    q.pin("import-pin", PIN);
    assert_eq!(q.state("import-pin"), "import-check");
    assert_eq!(q.open("import-check"), "import-check.unread");
    assert_eq!((q.text("zk", "identity"), q.flag("checked"), q.backup()), (id.clone(), false, (Some(NOW + 60), 0)));
    let who = zikaron_web::who::Who::read(&zikaron_web::Shelf::new(q.kept.clone(), random), 1).expect("read").expect("who");
    assert_eq!(who.items, vec![genesis]);
    assert_eq!(who.queue.items.len(), 1, "what waited to be anchored still waits");
    q.open("backup-words");
    q.act("RevealWords", &format!(r#"{{"pin":"{PIN}"}}"#));
    assert_eq!(q.words("backup-words").join(" "), words);
    let _ = std::fs::remove_dir_all(&machine);
}

#[test]
fn the_words_and_a_backup_are_given_only_for_the_passcode() {
    let _one = fast();
    let mut p = Page::fresh();
    let words = p.made();
    assert_eq!(p.open("backup-words"), "backup-words.ask");
    p.act("RevealWords", &format!(r#"{{"pin":"{OTHER_PIN}"}}"#));
    assert_eq!((p.state("backup-words").as_str(), p.int("backup-words", "left")), ("backup-words.wrong", Some(4)));
    assert!(p.words("backup-words").is_empty());
    p.act("RevealWords", &format!(r#"{{"pin":"{PIN}"}}"#));
    assert_eq!(p.words("backup-words"), words);
    p.open("backup");
    assert!(p.words("backup-words").is_empty());
    p.open("backup-file");
    let ask = |pin: &str, a: &str, b: &str| format!(r#"{{"pin":"{pin}","password":"{a}","again":"{b}"}}"#);
    p.act("ExportBackup", &ask(PIN, "seven77", "seven77"));
    assert_eq!(p.state("backup-file"), "backup-file.short");
    p.act("ExportBackup", &ask(PIN, PASSWORD, "backup-pass-2"));
    assert_eq!(p.state("backup-file"), "backup-file.differ");
    p.act("ExportBackup", &ask(OTHER_PIN, PASSWORD, PASSWORD));
    assert_eq!((p.state("backup-file").as_str(), p.int("backup-file", "left")), ("backup-file.bad-pin", Some(4)));
    assert!(p.given.is_empty());
}

#[test]
fn it_counts_as_backed_up_only_once_the_file_is_said_to_be_kept() {
    let _one = fast();
    let mut p = Page::fresh();
    p.made();
    assert_eq!(p.web.may_send().map_err(|f| f.what), Err("WNeedBackup"), "victim: one whose identity is on the chain and in no other place");
    p.open("backup-words");
    p.act("RevealWords", &format!(r#"{{"pin":"{PIN}"}}"#));
    assert!(p.web.may_send().is_err(), "the words alone bring no ledger back");
    p.open("backup-file");
    p.takes = false;
    let ask = format!(r#"{{"pin":"{PIN}","password":"{PASSWORD}","again":"{PASSWORD}"}}"#);
    p.act("ExportBackup", &ask);
    assert_eq!(p.state("backup-file"), "backup-file.blocked");
    p.takes = true;
    p.act("ExportBackup", &ask);
    assert_eq!(p.state("backup-file"), "backup-file.saved");
    p.act("save-again", "{}");
    assert_eq!((p.given.len(), p.given[0].0.ends_with(".zikaron")), (2, true));
    assert_eq!((p.given[0].1 == p.given[1].1, p.backup().0), (true, None));
    assert!(p.web.may_send().is_err(), "victim: one whose browser put the file nowhere");
    p.stores = false;
    p.act("backup-kept", "{}");
    assert!(p.backup().0.is_none() && p.web.may_send().is_err());
    p.stores = true;
    p.act("backup-kept", "{}");
    assert_eq!(p.backup().1, 0);
    assert!(p.web.may_send().is_ok());
    p.reload();
    p.start("null", false);
    p.open("unlock");
    p.act("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#));
    assert!(p.web.may_send().is_ok(), "it is still so after a reload");
}

#[test]
fn a_file_of_another_kind_a_newer_one_and_a_damaged_one_are_told_apart() {
    let _one = fast();
    let mut p = Page::fresh();
    p.made();
    let good = p.backed_up();
    let mut q = Page::on(Default::default());
    q.start("null", false);
    q.open("import-file");
    q.pick("pick-backup", "picture.png", good.clone());
    assert_eq!(q.state("import-file"), "import-file.not-ours");
    let peek = |q: &mut Page, bytes: Vec<u8>| {
        q.open("import-file");
        q.pick("pick-backup", "a.zikaron", bytes);
        q.act("PeekBackup", &format!(r#"{{"password":"{PASSWORD}"}}"#));
        q.state("import-file")
    };
    assert_eq!(peek(&mut q, b"not a backup".to_vec()), "import-file.not-ours");
    let text = String::from_utf8_lossy(&good[..60]).into_owned();
    let at = good.windows(10).position(|w| w == b"\"format\":1").unwrap_or_else(|| panic!("{text}"));
    let mut newer = good.clone();
    newer[at + 9] = b'2';
    assert_eq!(peek(&mut q, newer), "import-file.too-new", "victim: one told his backup is damaged when his page is old");
    let mut bad = good.clone();
    let last = bad.len() - 1;
    bad[last] ^= 1;
    assert_eq!(peek(&mut q, bad), "import-file.bad-pass");
    assert_eq!(peek(&mut q, good), "import-file.opened");
}

#[test]
fn an_identity_that_wrote_on_a_chain_the_site_gives_no_node_for_is_not_taken_as_checked() {
    let _one = fast();
    let mut p = Page::fresh();
    p.made();
    let shelf = zikaron_web::Shelf::new(p.kept.clone(), random);
    let who = zikaron_web::who::Who::read(&shelf, 1).expect("read").expect("who");
    assert!(who.unserved(1).is_empty());
    let e = who.export(&shelf, PASSWORD, NOW).expect("exported");
    let (created, plain) = zikaron_vault::backup::open(&e.bytes, PASSWORD).expect("opens");
    let mut package = zikaron_vault::backup::package_of(&plain, |_| None).expect("a package");
    let queue = package.files.iter_mut().find(|f| f.rel.ends_with("queue.json")).expect("a queue");
    let mut q = zikaron_vault::queue::Queue::parse(&queue.bytes, 1).expect("reads");
    q.anchored.push((format!("0x{}", "ab".repeat(32)), 10));
    queue.bytes = q.to_bytes();
    let bytes = zikaron_vault::backup::seal(&zikaron_vault::backup::package_bytes(&package), PASSWORD, created, zikaron_vault::keybox::params(), &[1; 24], &[2; 32]).expect("sealed");
    zikaron_vault::keybox::lock();
    let mut q = Page::fresh();
    q.open("import-file");
    q.pick("pick-backup", "a.zikaron", bytes);
    q.act("PeekBackup", &format!(r#"{{"password":"{PASSWORD}"}}"#));
    q.open("import-pin");
    q.pin("import-pin", PIN);
    assert_eq!(q.open("import-check"), "import-check.unread");
    assert_eq!(q.fault("import-check"), "WChainNotServed", "victim: one whose newer records on Optimism are not looked for");
    let args = q.page("import-check").member("fault").and_then(|f| f.member("args")).and_then(Value::as_arr).cloned().unwrap_or_default();
    assert_eq!(args, vec![Value::Str("10".into())]);
    assert_eq!(q.web.may_write().map_err(|f| f.what), Err("WChainNotServed"));
}
