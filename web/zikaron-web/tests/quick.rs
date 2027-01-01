mod common;

use common::*;
use zikaron::json::Value;
use zikaron_web::quick::KEY;

fn bytes(b: u8) -> String {
    format!("[{}]", vec![b.to_string(); 32].join(","))
}

fn made(secret: u8) -> String {
    format!(r#"{{"id":"0x0102030405","salt":"0x{}","secret":{}}}"#, "07".repeat(32), bytes(secret))
}

fn secret(b: u8) -> String {
    format!(r#"{{"secret":{}}}"#, bytes(b))
}

const RIGHT: u8 = 0x42;

fn with_quick() -> Page {
    let mut p = Page::on(Default::default());
    p.start("null", true);
    let words = p.to_the_words();
    p.confirm(&words);
    p.open("new-ledger");
    p.act("Genesis", "{}");
    assert_eq!(p.state("new-ledger"), "quick", "once the ledger is there");
    assert_eq!((p.open("quick").as_str(), p.text("quick", "way").as_str()), ("quick", "new"));
    p.act("quick-on", "{}");
    assert_eq!(p.state("quick"), "quick.asking");
    p.act("quick-made", &made(RIGHT));
    assert_eq!((p.state("quick").as_str(), p.kept.contains_key(KEY)), ("quick.done", true));
    p.act("quick-skip", "{}");
    assert_eq!(p.state("quick"), "new-done");
    p.open("settings");
    assert_eq!(p.text("zk", "quick"), "on");
    p.act("Lock", "{}");
    assert_eq!(p.open("unlock"), "unlock");
    p
}

#[test]
fn a_face_or_a_finger_opens_the_vault_the_passcode_was_set_for() {
    let _one = fast();
    let mut p = with_quick();
    let sealed = p.page("unlock").member("quick").cloned().expect("a sealed copy");
    assert_eq!((sealed.member("id").and_then(Value::as_str), sealed.member("salt").and_then(Value::as_str).map(str::len)), (Some("0x0102030405"), Some(66)), "the page can ask the browser");
    p.act("quick-open", "{}");
    assert_eq!(p.state("unlock"), "unlock.asking");
    p.act("quick-secret", &secret(RIGHT));
    assert_eq!((p.state("unlock").as_str(), p.flag("unlocked")), ("home", true));
    p.open("backup-file");
    p.act("ExportBackup", &format!(r#"{{"pin":"","password":"{PASSWORD}","again":"{PASSWORD}"}}"#));
    assert_eq!(p.state("backup-file"), "backup-file.bad-pin", "a backup is still asked the passcode for");
}

#[test]
fn a_secret_that_does_not_open_leaves_the_passcode_its_tries_and_takes_the_copy_away() {
    let _one = fast();
    for args in [secret(0x43), r#"{"secret":[66]}"#.into(), "{}".into()] {
        let mut p = with_quick();
        p.act("Unlock", &format!(r#"{{"pin":"{OTHER_PIN}"}}"#));
        assert_eq!(p.int("unlock", "left"), Some(4));
        p.act("quick-open", "{}");
        p.act("quick-refused", r#"{"why":"missed","detail":"NotAllowedError"}"#);
        assert_eq!((p.state("unlock").as_str(), p.text("unlock", "detail").as_str(), p.kept.contains_key(KEY)), ("unlock.missed", "NotAllowedError", true), "one cancelled takes nothing away");
        p.act("quick-open", "{}");
        p.act("quick-secret", &args);
        assert_eq!((p.state("unlock").as_str(), p.flag("unlocked"), p.kept.contains_key(KEY), p.page("unlock").member("quick")), ("unlock.gone", false, false, Some(&Value::Null)));
        p.act("Unlock", &format!(r#"{{"pin":"{OTHER_PIN}"}}"#));
        assert_eq!(p.int("unlock", "left"), Some(3), "victim: one whose wet finger uses up the tries at the passcode");
        p.act("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#));
        assert_eq!(p.state("unlock"), "home");
        zikaron_vault::keybox::lock();
    }
}

#[test]
fn five_wrong_passcodes_shut_the_face_out_too() {
    let _one = fast();
    let mut p = with_quick();
    p.act("use-pin", "{}");
    assert_eq!(p.state("unlock"), "unlock.pin");
    for _ in 0..5 {
        p.act("Unlock", &format!(r#"{{"pin":"{OTHER_PIN}"}}"#));
    }
    assert_eq!(p.state("unlock"), "unlock.dead");
    p.open("unlock");
    assert_eq!((p.state("unlock").as_str(), p.page("unlock").member("quick")), ("unlock.dead", Some(&Value::Null)));
    assert!(!p.step("quick-open", "{}") && !p.step("quick-secret", &secret(RIGHT)));
}

#[test]
fn turned_off_the_copy_is_gone_and_turning_it_on_later_asks_the_passcode() {
    let _one = fast();
    let mut p = with_quick();
    p.act("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#));
    p.open("settings");
    p.act("quick-off", "{}");
    assert_eq!((p.kept.contains_key(KEY), p.text("zk", "quick").as_str()), (false, "off"), "victim: one who turned it off on a borrowed computer");
    let settings = |p: &mut Page| {
        assert!(p.step("Open", r#"{"screen":"quick","args":{"way":"settings"}}"#));
        p.state("quick")
    };
    assert_eq!(settings(&mut p), "quick.pin");
    assert!(!p.step("quick-on", "{}"), "not before the passcode");
    p.act("quick-pin", &format!(r#"{{"pin":"{OTHER_PIN}"}}"#));
    assert_eq!((p.state("quick").as_str(), p.int("quick", "left")), ("quick.wrong", Some(4)));
    assert!(p.step("quick-pin", &format!(r#"{{"pin":"{PIN}"}}"#)));
    assert_eq!(p.state("quick"), "quick.checking");
    p.settle();
    assert_eq!(p.state("quick"), "quick");
    p.act("quick-on", "{}");
    p.act("quick-refused", r#"{"why":"missed","detail":null}"#);
    assert_eq!(p.state("quick"), "quick.missed");
    p.act("quick-on", "{}");
    p.act("quick-refused", r#"{"why":"no-seal"}"#);
    assert_eq!(p.state("quick"), "quick.no-seal");
    assert_eq!(settings(&mut p), "quick.pin");
    p.act("quick-pin", &format!(r#"{{"pin":"{PIN}"}}"#));
    p.act("quick-on", "{}");
    p.stores = false;
    p.act("quick-made", &made(RIGHT));
    assert_eq!((p.state("quick").as_str(), p.fault("quick").as_str(), p.kept.contains_key(KEY)), ("quick", "WNotStored", false));
    p.stores = true;
    p.act("quick-on", "{}");
    p.act("quick-made", &made(RIGHT));
    p.act("quick-skip", "{}");
    assert_eq!((p.state("quick").as_str(), p.kept.contains_key(KEY)), ("settings", true));
}

#[test]
fn a_browser_without_it_is_never_asked_and_no_backup_carries_the_copy() {
    let _one = fast();
    let mut p = Page::fresh();
    p.made();
    p.open("settings");
    assert_eq!(p.text("zk", "quick"), "none");
    assert_eq!(p.open("quick"), "home");
    let mut p = with_quick();
    p.act("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#));
    let b = p.backed_up();
    let (_, plain) = zikaron_vault::backup::open(&b, PASSWORD).expect("opens");
    let sealed = zikaron::hexfmt::encode(&p.kept[KEY]);
    assert!(!String::from_utf8_lossy(&plain).contains(&sealed[2..]) && !String::from_utf8_lossy(&plain).contains(KEY));
}

#[test]
fn a_copy_of_another_vault_or_a_damaged_one_is_thrown_away() {
    let _one = fast();
    let mut p = with_quick();
    let own = p.kept[KEY].clone();
    let foreign = zikaron_webunlock::seal(
        zikaron_web::quick::PRODUCT,
        &[0x42; 32],
        &zikaron_webunlock::Head { credential: vec![1], input: [2; 32] },
        &zikaron_webunlock::Fresh { salt: [3; 32], nonce: [4; 24] },
        &[5; 32],
    )
    .expect("sealed");
    let words = p.kept.clone();
    p.kept.insert(KEY.into(), foreign);
    p.reload();
    p.start("null", true);
    p.open("unlock");
    p.act("quick-open", "{}");
    p.act("quick-secret", &secret(RIGHT));
    assert_eq!((p.state("unlock").as_str(), p.flag("unlocked"), p.kept.contains_key(KEY)), ("unlock.gone", false, false), "victim: one let into a page whose keys do not open");
    let mut p = Page::on(words);
    p.kept.insert(KEY.into(), own[..own.len() / 2].to_vec());
    p.reload();
    p.start("null", true);
    p.open("unlock");
    assert!(!p.step("quick-open", "{}"), "a damaged copy is not offered");
}

#[test]
fn it_is_offered_after_an_import_too_and_may_be_skipped() {
    let _one = fast();
    let mut p = Page::on(Default::default());
    p.start("null", true);
    p.import_words(WORDS);
    p.open("import-pin");
    p.pin("import-pin", PIN);
    assert_eq!(p.state("import-pin"), "quick");
    assert_eq!((p.open("quick").as_str(), p.text("quick", "way").as_str()), ("quick", "import"));
    p.act("quick-skip", "{}");
    p.open("settings");
    assert_eq!((p.state("quick").as_str(), p.text("zk", "quick").as_str()), ("import-check", "off"));
}
