mod common;

use common::ground::{Ground, Say, ETH};
use common::*;
use zikaron::json::Value;

fn args(p: &Page, page: &str) -> Vec<String> {
    p.page(page).member("fault").and_then(|f| f.member("args")).and_then(Value::as_arr).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn wrote_one() -> (Page, Vec<String>, Vec<u8>, Ground) {
    let mut p = Page::fresh();
    let words = p.made();
    let backup = p.backed_up();
    let chain = p.on_chain();
    (p, words, backup, chain)
}

fn key_of(words: &[String]) -> [u8; 32] {
    let e = zikaron_vault::words::entropy_of(&words.join(" ")).expect("words");
    zikaron_vault::words::derive(&e, &zikaron_vault::family::path(zikaron_vault::roles::Role::Author)).expect("a key")
}

fn from_backup(bytes: Vec<u8>, chain: &Ground) -> Page {
    zikaron_vault::keybox::lock();
    let mut q = Page::fresh();
    q.chain = Some(chain.clone());
    restores(&mut q, bytes);
    q
}

fn restores(q: &mut Page, bytes: Vec<u8>) {
    q.open("import-file");
    q.pick("pick-backup", "a.zikaron", bytes);
    q.act("PeekBackup", &format!(r#"{{"password":"{PASSWORD}"}}"#));
    assert_eq!(q.state("import-file"), "import-file.opened");
    q.open("import-pin");
    q.pin("import-pin", PIN);
    assert_eq!(q.state("import-pin"), "import-check");
}

fn from_words(words: &[String], chain: &Ground) -> Page {
    zikaron_vault::keybox::lock();
    let mut q = Page::fresh();
    q.chain = Some(chain.clone());
    q.import_words(&words.join(" "));
    q.open("import-pin");
    q.pin("import-pin", PIN);
    q
}

#[test]
fn an_import_is_checked_against_the_chain_before_anything_is_written() {
    let _one = fast();
    let (p, words, backup, chain) = wrote_one();
    let genesis = p.whose().items[0].clone();
    chain.anchors(&key_of(&words), &genesis, false);
    let mut q = from_backup(backup, &chain);
    assert_eq!(q.web.may_write().map_err(|f| f.what), Err("FaultWhatLedgerNotFetched"));
    assert!(q.step("Open", r#"{"screen":"import-check"}"#));
    assert_eq!(q.state("import-check"), "import-check.reading");
    q.settle();
    assert_eq!((q.state("import-check").as_str(), q.int("import-check", "onChain"), q.int("import-check", "here"), q.int("import-check", "newer")), ("import-check.ok", Some(1), Some(1), Some(0)));
    let read = q.page("import-check").member("read").cloned().expect("read");
    assert_eq!((read.member("state").and_then(Value::as_str), read.member("agreed").and_then(Value::as_int)), (Some("agreed"), Some(2)));
    assert!(q.flag("checked") && q.web.may_write().is_ok());
    assert!(q.whose().queue.items.is_empty(), "victim: one who pays again for what already stands on the chain");
    q.reload();
    q.start("null", false);
    q.unlock();
    assert!(q.flag("checked"), "it was stored");
}

#[test]
fn records_on_the_chain_that_are_not_here_shut_writing_until_a_backup_brings_them() {
    let _one = fast();
    let (p, words, backup, chain) = wrote_one();
    chain.anchors(&key_of(&words), &p.whose().items[0], false);
    let mut q = from_words(&words, &chain);
    assert_eq!(q.open("import-check"), "import-check.behind", "victim: one who begins a second ledger beside his own");
    assert_eq!((q.int("import-check", "newer"), q.int("import-check", "here")), (Some(1), Some(0)));
    assert_eq!(q.web.may_write().map_err(|f| f.what), Err("FaultWhatLedgerNotFetched"));
    assert_eq!(q.open("home"), "home");
    q.open("import-file");
    let other = {
        zikaron_vault::keybox::lock();
        let mut o = Page::fresh();
        o.made();
        o.backed_up()
    };
    q.reload();
    q.start("null", false);
    q.unlock();
    restores_not(&mut q, other);
    restores(&mut q, backup);
    assert_eq!(q.open("import-check"), "import-check.ok", "victim: one told to restore a backup who then may not");
    assert!(q.flag("checked") && q.whose().items.len() == 1 && q.backup().0.is_some());
}

fn restores_not(q: &mut Page, bytes: Vec<u8>) {
    q.open("import-file");
    q.pick("pick-backup", "a.zikaron", bytes);
    q.act("PeekBackup", &format!(r#"{{"password":"{PASSWORD}"}}"#));
    q.open("import-pin");
    q.pin("import-pin", PIN);
    assert_eq!(q.fault("import-pin"), "WOneIdentity", "another identity's backup does not push this one out");
}

#[test]
fn one_place_that_answers_is_taken_and_said_to_be_alone_and_two_apart_or_none_are_not() {
    let _one = fast();
    let (_, words, _, chain) = wrote_one();
    let mut q = from_words(&words, &chain);
    let read = |q: &Page| {
        let r = q.page("import-check").member("read").cloned().expect("read");
        (r.member("state").and_then(Value::as_str).unwrap_or_default().to_string(), r.member("silent").and_then(Value::as_arr).map(Vec::len).unwrap_or(9))
    };
    chain.bend(|_| Some(Say::Cut));
    assert_eq!((q.open("import-check").as_str(), read(&q)), ("import-check.unread", ("down".into(), 2)));
    assert!(!q.flag("checked"));
    chain.bend(|a| (a.method == "eth_getLogs" && a.node < 2).then(|| if a.node == 0 { a.said.clone() } else { Say::Ok(r#"[{"address":"0x36ea8a857a5fe813429d4d9947000c644a88809a","blockHash":"0x11","blockNumber":"0x1943fd0","data":"0x","logIndex":"0x0","topics":[],"transactionHash":"0x11","transactionIndex":"0x0"}]"#.into()) }).or((a.node == 2).then_some(Say::Cut)));
    q.act("refresh", "{}");
    assert_eq!((q.state("import-check").as_str(), read(&q).0.as_str()), ("import-check.unread", "disagree"), "victim: one whose newer records one of two nodes hides");
    assert!(!q.flag("checked"));
    chain.bend(|a| (a.node == 1).then_some(Say::Cut));
    q.act("refresh", "{}");
    assert_eq!((q.state("import-check").as_str(), read(&q)), ("import-check.ok", ("single".into(), 1)));
    assert!(q.flag("checked"));
}

#[test]
fn a_mark_the_browser_did_not_store_is_not_said_to_be_gone() {
    let _one = fast();
    let (_, words, _, chain) = wrote_one();
    let mut q = from_words(&words, &chain);
    q.stores = false;
    assert_eq!((q.open("import-check").as_str(), q.fault("import-check").as_str()), ("import-check.unread", "WNotStored"));
    assert!(!q.flag("checked"));
}

#[test]
fn an_identity_whose_home_is_on_another_chain_reads_and_does_not_write() {
    let _one = fast();
    let (p, _, _, chain) = wrote_one();
    let mut q = Page::on(p.kept.clone());
    q.chain = Some(chain.clone());
    q.start("null", false);
    q.unlock();
    let shelf = zikaron_web::Shelf::new(q.kept.clone(), random);
    let mut who = q.whose();
    let home = zikaron_ledger::face::Writer::of(&who.items).expect("a root").home(10).expect("a body");
    who.queue.chain = 1;
    who.write(&shelf, zikaron_ledger::face::ENTRY_TYPE, home, NOW).expect("written");
    shelf.leave();
    shelf.landed(true);
    let kept = shelf.keys().into_iter().map(|k| (k.clone(), shelf.get(&k).expect("bytes"))).collect();
    chain.fund(&q.text("zk", "identity"), ETH);
    let mut q = Page::on(kept);
    q.chain = Some(chain);
    q.start("null", false);
    q.unlock();
    assert_eq!(q.web.may_write().map_err(|f| (f.what, f.args)), Err(("WHomeElsewhere", vec!["10".to_string()])), "victim: one whose link is written where his home chain never sees it");
    assert_eq!((q.open("import-check").as_str(), q.fault("import-check").as_str(), args(&q, "import-check")), ("import-check.unread", "WHomeElsewhere", vec!["10".to_string()]));
    assert_eq!(q.open("link"), "link", "it is still read");
    q.open("link-account");
    q.act("FaceAccount", r#"{"platform":"web","handle":"a.example"}"#);
    assert_eq!((q.state("link-account").as_str(), q.fault("link-account").as_str(), q.whose().plan.0.len()), ("link-account", "WHomeElsewhere", 0));
}
