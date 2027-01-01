mod common;

use common::*;
use zikaron::json::Value;

#[test]
fn twelve_words_bring_the_identity_and_nothing_is_written_before_the_chain_is_checked() {
    let _one = fast();
    let mut p = Page::fresh();
    p.import_words(WORDS);
    assert_eq!(p.open("import-pin"), "import-pin");
    assert_eq!(p.text("import-pin", "way"), "words");
    p.pin("import-pin", PIN);
    assert_eq!(p.state("import-pin"), "import-check");
    assert_eq!(p.open("import-check"), "import-check.unread");
    assert_eq!(p.text("zk", "identity"), "0x58a57ed9d8d624cbd12e2c467d34787555bb1b25");
    assert!(!p.flag("checked"));
    assert_eq!(p.web.may_write().map_err(|f| f.what), Err("FaultWhatLedgerNotFetched"), "victim: one who writes a second ledger beside the one on another machine");
    assert_eq!(p.open("home"), "home", "it is not asked to begin a ledger either");
    p.reload();
    p.start("null", false);
    p.open("unlock");
    p.act("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#));
    assert!(!p.flag("checked"), "a reload does not check it");
}

#[test]
fn words_too_few_not_listed_or_not_a_phrase_are_told_apart() {
    let _one = fast();
    let mut p = Page::fresh();
    p.open("import-words");
    let line = |w: &[&str]| format!(r#"{{"words":[{}]}}"#, w.iter().map(|x| format!("\"{x}\"")).collect::<Vec<_>>().join(","));
    let words: Vec<&str> = WORDS.split(' ').collect();
    p.act("ImportIdentity", &line(&words[..11]));
    assert_eq!(p.state("import-words"), "import-words.count");
    let mut odd = words.clone();
    odd[4] = "wavee";
    p.act("ImportIdentity", &line(&odd));
    assert_eq!((p.state("import-words").as_str(), p.int("import-words", "at")), ("import-words.unlisted", Some(5)));
    let mut swapped = words.clone();
    swapped[11] = "zoo";
    p.act("ImportIdentity", &line(&swapped));
    assert_eq!(p.state("import-words"), "import-words.invalid");
    let shouted: Vec<String> = words.iter().map(|w| format!(" {} ", w.to_uppercase())).collect();
    p.act("ImportIdentity", &line(&shouted.iter().map(String::as_str).collect::<Vec<_>>()));
    assert_eq!(p.state("import-words"), "import-pin");
    assert!(p.kept.is_empty(), "nothing is stored before the passcode");
}

#[test]
fn a_browser_holds_one_identity() {
    let _one = fast();
    let mut p = Page::fresh();
    p.made();
    let id = p.text("zk", "identity");
    assert_eq!(p.open("new-pin"), "home");
    p.open("import-words");
    let args = WORDS.split(' ').map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(",");
    p.act("ImportIdentity", &format!(r#"{{"words":[{args}]}}"#));
    assert_eq!((p.state("import-words"), p.text("zk", "identity")), ("home".to_string(), id));
}

#[test]
fn what_was_agreed_to_and_not_yet_written_is_among_what_waits() {
    use zikaron_web::plan::{Plan, Row};
    let _one = fast();
    let mut p = Page::fresh();
    p.made();
    p.open("home");
    let waits = |p: &Page| p.page("home").member("pending").and_then(Value::as_arr).cloned().unwrap_or_default();
    assert!(waits(&p).is_empty());
    let shelf = zikaron_web::Shelf::new(p.kept.clone(), random);
    let mut who = zikaron_web::who::Who::read(&shelf, 1).expect("read").expect("who");
    who.plan_for(&shelf, Plan(vec![Row::Account { platform: "youtube".into(), handle: "a channel".into() }])).expect("kept");
    shelf.leave();
    shelf.landed(true);
    let kept: std::collections::BTreeMap<String, Vec<u8>> = shelf.keys().into_iter().map(|k| (k.clone(), shelf.get(&k).expect("bytes"))).collect();
    let mut p = Page::on(kept);
    p.start("null", false);
    p.open("unlock");
    p.act("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#));
    p.open("home");
    let w = waits(&p);
    assert_eq!((w.len(), w[0].member("kind").and_then(Value::as_str), w[0].member("handle").and_then(Value::as_str)), (1, Some("account"), Some("a channel")));
    assert_eq!(p.backup().1, 1, "it is no entry of the ledger yet");
}
