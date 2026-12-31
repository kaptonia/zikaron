mod common;

use common::*;

#[test]
fn an_identity_brought_in_writes_nothing_until_its_ledger_is_checked_and_a_phone_mark_of_another_is_taken_over() {
    let r = root("writer");
    let mut h = hand(&r);
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"SetPin","pin":"{PIN}","again":"{PIN}"}}"#))));
    quiet(&mut h);
    let gate = |h: &mut app::handset::Hand| look(h, "shell", "{}").member("mayWrite").map(|g| text(g, "kind").to_string());
    assert_eq!(gate(&mut h).as_deref(), Some("key"), "no identity yet");
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"ImportIdentity","words":"{WORDS}","seat":"author","label":"t","network":"custom"}}"#))));
    quiet(&mut h);
    assert_eq!(gate(&mut h).as_deref(), Some("ro"), "victim: one whose desktop and phone both write one ledger, and break it");
    let bar = |h: &mut app::handset::Hand| look(h, "shell", "{}").member("banner").map(|b| text(b, "kind").to_string());
    assert_eq!(bar(&mut h).as_deref(), Some("unfetched"));
    app::restorex::clear(h.shell.home.as_ref().expect("a home")).expect("checked");
    h.shell.unfetched = None;
    assert_eq!(gate(&mut h).as_deref(), Some("book"), "checked and nothing on chain: a ledger can be begun");
    assert!(ok(&ask(&mut h, r#"{"do":"Genesis","statement":""}"#)));
    quiet(&mut h);
    assert_eq!(gate(&mut h), None);
    let _ = std::fs::remove_dir_all(&r);
}
