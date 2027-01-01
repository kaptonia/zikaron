mod common;

use common::*;
use zikaron::json::Value;

#[test]
fn a_new_identity_is_made_with_its_ledger_and_reads_back_after_a_reload() {
    let _one = fast();
    let mut p = Page::fresh();
    assert_eq!(p.open("start"), "start");
    let words = p.made();
    assert_eq!(words.len(), 12);
    let id = p.text("zk", "identity");
    assert!(id.starts_with("0x") && p.flag("unlocked") && p.flag("checked") && p.flag("words"));
    assert_eq!(p.backup(), (None, 1), "one entry, never backed up");
    assert_eq!(p.open("home"), "home");
    p.reload();
    p.start("null", false);
    assert_eq!(p.open("start"), "unlock", "victim: one shown the first screen again, as if nothing were kept");
    assert_eq!((p.text("zk", "identity").as_str(), p.flag("taken")), ("", true), "locked: whose it is stays sealed");
    assert_eq!(p.open("unlock"), "unlock");
    p.act("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#));
    assert_eq!(p.state("unlock"), "home");
    assert_eq!(p.text("zk", "identity"), id);
    let plain = words.join(" ");
    for (k, b) in &p.kept {
        assert!(!b.windows(plain.len()).any(|w| w == plain.as_bytes()) && !b.windows(PIN.len()).any(|w| w == PIN.as_bytes()), "{k}");
    }
}

#[test]
fn a_passcode_out_of_shape_too_simple_or_typed_twice_unlike_makes_nothing() {
    let _one = fast();
    let mut p = Page::fresh();
    p.open("new-pin");
    for (pin, sub) in [("Zk3mQ7x", "shape"), ("Zk3mQ7xpp", "shape"), ("Zk3m-7xp", "shape"), ("", "shape"), ("11111111", "simple"), ("12345678", "simple"), ("19991231", "simple")] {
        p.act("pin-first", &format!(r#"{{"pin":"{pin}"}}"#));
        assert_eq!(p.state("new-pin"), format!("new-pin.{sub}"), "victim: one whose keys a guess opens: {pin:?}");
    }
    assert!(!p.step("SetPin", &format!(r#"{{"pin":"{PIN}"}}"#)), "nothing to compare it with");
    p.act("pin-first", &format!(r#"{{"pin":"{PIN}"}}"#));
    p.act("SetPin", &format!(r#"{{"pin":"{OTHER_PIN}"}}"#));
    assert_eq!((p.state("new-pin").as_str(), p.kept.len()), ("new-pin.differ", 0));
    p.act("pin-back", "{}");
    assert_eq!(p.state("new-pin"), "new-pin");
}

#[test]
fn an_identity_is_kept_only_once_its_three_words_are_given_right() {
    let _one = fast();
    let mut p = Page::fresh();
    let mut words = p.to_the_words();
    let first = p.page("new-check").member("picks").cloned();
    assert_eq!(first, None);
    p.open("new-check");
    let picks: Vec<usize> = p.page("new-check").member("picks").and_then(Value::as_arr).expect("picks").iter().filter_map(|x| x.as_int().map(|n| n as usize)).collect();
    assert_eq!(picks.len(), 3);
    let right = words[picks[1]].clone();
    words[picks[1]] = "zoo".into();
    p.confirm(&words);
    assert_eq!(p.state("new-check"), "new-check.wrong", "victim: one who never wrote the words down");
    assert_eq!(p.page("new-check").member("bad").and_then(Value::as_arr).map(Vec::len), Some(1));
    assert!(p.kept.keys().all(|k| !k.starts_with("identities")), "nothing is registered: {:?}", p.kept.keys());
    words[picks[1]] = right;
    p.confirm(&words);
    assert_eq!(p.state("new-check"), "new-ledger");
    assert!(p.kept.keys().any(|k| k.starts_with("identities")));
}

#[test]
fn the_words_leave_the_page_with_their_screen_and_a_new_set_can_be_dropped() {
    let _one = fast();
    let mut p = Page::fresh();
    p.to_the_words();
    p.open("start");
    assert!(p.words("new-words").is_empty(), "victim: one whose words a later screen still holds");
    p.open("new-words");
    p.act("DropFresh", "{}");
    assert_eq!((p.state("new-words").as_str(), p.kept.len()), ("start", 0));
    assert_eq!(p.open("new-words"), "start");
}

#[test]
fn what_the_browser_did_not_store_is_not_said_to_be_made() {
    let _one = fast();
    let mut p = Page::fresh();
    p.stores = false;
    p.open("new-pin");
    p.pin("new-pin", PIN);
    assert_eq!((p.state("new-pin").as_str(), p.fault("new-pin").as_str()), ("new-pin", "WStoreFail"));
    p.stores = true;
    let words = p.to_the_words();
    p.confirm(&words);
    p.open("new-ledger");
    p.stores = false;
    p.act("Genesis", "{}");
    assert_eq!(p.state("new-ledger"), "new-ledger.store-fail", "victim: one told of a ledger that is gone after a reload");
    p.stores = true;
    p.act("Genesis", "{}");
    assert_eq!(p.state("new-ledger"), "new-done");
    assert_eq!(p.backup().1, 1, "one beginning, not two");
}

#[test]
fn five_wrong_passcodes_lock_the_vault_and_each_is_stored_before_it_is_tried() {
    let _one = fast();
    let mut p = Page::fresh();
    let words = p.made().join(" ");
    p.open("settings");
    p.act("Lock", "{}");
    assert_eq!((p.state("settings").as_str(), p.flag("unlocked")), ("unlock", false));
    p.open("unlock");
    for left in [4u64, 3, 2] {
        p.act("Unlock", &format!(r#"{{"pin":"{OTHER_PIN}"}}"#));
        assert_eq!((p.state("unlock"), p.int("unlock", "left")), ("unlock.wrong".to_string(), Some(left)));
    }
    assert!(p.step("Unlock", &format!(r#"{{"pin":"{OTHER_PIN}"}}"#)));
    let t = p.web.tick(p.now_ms);
    let save = t.save.expect("the try is stored first");
    let (_, bytes) = &save.changes[0];
    assert!(String::from_utf8_lossy(bytes.as_ref().expect("the key store")).contains(r#""wrong":4"#), "victim: one whose page is closed at each guess, with no count kept");
    p.kept.insert(save.changes[0].0.clone(), bytes.clone().expect("bytes"));
    p.reload();
    p.start("null", false);
    p.open("unlock");
    p.act("Unlock", &format!(r#"{{"pin":"{OTHER_PIN}"}}"#));
    assert_eq!(p.state("unlock"), "unlock.dead");
    p.open("unlock");
    assert_eq!(p.state("unlock"), "unlock.dead");
    assert!(!p.step("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#)), "the right one opens nothing now");
    p.import_words(WORDS);
    p.open("import-pin");
    p.pin("import-pin", OTHER_PIN);
    assert_eq!(p.fault("import-pin"), "WOneIdentity", "another identity's words do not open this one");
    p.import_words(&words);
    p.open("import-pin");
    p.pin("import-pin", OTHER_PIN);
    assert_eq!(p.state("import-pin"), "import-check");
    assert_eq!(p.open("import-check"), "import-check.unread", "no node answers here");
    assert!(p.flag("checked"), "what was checked before stays so");
    assert_eq!(p.backup().1, 1, "the ledger is still here");
}

#[test]
fn a_right_passcode_clears_the_count() {
    let _one = fast();
    let mut p = Page::fresh();
    p.made();
    for _ in 0..3 {
        p.open("settings");
        p.act("Lock", "{}");
        p.open("unlock");
        for _ in 0..2 {
            p.act("Unlock", &format!(r#"{{"pin":"{OTHER_PIN}"}}"#));
        }
        p.act("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#));
        assert_eq!(p.state("unlock"), "home", "victim: one locked out by tries of past days");
        p.reload();
        p.start("null", false);
        p.open("unlock");
        p.act("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#));
    }
}

#[test]
fn no_turn_of_the_page_derives_a_key_more_than_once() {
    let _one = fast();
    fn walks(p: &mut Page, what: &str, act: impl FnOnce(&mut Page)) -> usize {
        act(p);
        let mut turns = 0;
        for _ in 0..1000 {
            let before = zikaron_vault::crypto::derivations();
            let t = p.web.tick(p.now_ms);
            let n = zikaron_vault::crypto::derivations() - before;
            assert!(n <= 1, "victim: one whose page stands still for several seconds and looks dead: {what} takes {n} at once");
            turns += n;
            if p.beat(t) {
                return turns;
            }
        }
        panic!("{what} never ends")
    }
    let pin = format!(r#"{{"pin":"{PIN}"}}"#);
    let sets = |p: &mut Page, page: &str| {
        p.open(page);
        p.act("pin-first", &pin);
        walks(p, page, |p| assert!(p.step("SetPin", &pin)))
    };
    let mut p = Page::fresh();
    assert_eq!(sets(&mut p, "new-pin"), 1);
    p.open("new-words");
    p.act("RevealWords", "{}");
    let words = p.words("new-words");
    p.open("new-check");
    let given = words.iter().map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(",");
    assert_eq!(walks(&mut p, "the words told back", |p| assert!(p.step("ConfirmIdentity", &format!(r#"{{"words":[{given}]}}"#)))), 3);
    assert_eq!(p.state("new-check"), "new-ledger");
    p.open("new-ledger");
    p.act("Genesis", "{}");
    p.open("backup-file");
    assert_eq!(walks(&mut p, "a backup", |p| assert!(p.step("ExportBackup", &format!(r#"{{"pin":"{PIN}","password":"{PASSWORD}","again":"{PASSWORD}"}}"#)))), 3);
    assert_eq!(p.state("backup-file"), "backup-file.saved");
    let backup = p.given.last().expect("a backup").1.clone();
    p.act("backup-kept", "{}");
    p.reload();
    p.start("null", false);
    p.open("unlock");
    assert_eq!(walks(&mut p, "a passcode", |p| assert!(p.step("Unlock", &pin))), 1);
    p.reload();
    p.start("null", false);
    p.import_words(&words.join(" "));
    assert_eq!(sets(&mut p, "import-pin"), 2, "a new passcode by the words");
    assert_eq!(p.state("import-pin"), "import-check");
    let mut q = Page::fresh();
    zikaron_vault::keybox::lock();
    q.import_words(&words.join(" "));
    assert_eq!(sets(&mut q, "import-pin"), 4);
    zikaron_vault::keybox::lock();
    let mut q = Page::fresh();
    q.open("import-file");
    q.pick("pick-backup", "a.zikaron", backup);
    assert_eq!(walks(&mut q, "a backup opened", |p| assert!(p.step("PeekBackup", &format!(r#"{{"password":"{PASSWORD}"}}"#)))), 1);
    assert_eq!(sets(&mut q, "import-pin"), 4);
    assert_eq!(q.state("import-pin"), "import-check");
}
