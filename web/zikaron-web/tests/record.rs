mod common;

use common::ground::{Ground, Say, BLOCK_SECS, ETH};
use common::*;
use zikaron::cryptox::sha256;
use zikaron::hexfmt::encode;
use zikaron::json::Value;
use zikaron_ledger::book::{self, Kind};

const WORK: &[u8] = b"the bytes of a picture";
const FROM_SITE: &str = r#"{"do":"record","accounts":[],"consents":[],"ref":"poster-7","back":"ok"}"#;
const FROM_SITE_BARE: &str = r#"{"do":"record","accounts":[],"consents":[],"ref":"","back":"none"}"#;

fn made() -> (Page, Ground) {
    let mut p = Page::fresh();
    p.made();
    p.backed_up();
    let chain = p.on_chain();
    chain.fund(&p.text("zk", "identity"), ETH);
    (p, chain)
}

fn last(p: &Page) -> book::Entry {
    p.whose().items.iter().filter_map(|b| book::check(b).ok()).max_by_key(|e| e.seq).expect("an entry")
}

fn written(p: &mut Page, name: &str, bytes: &[u8], label: &str) -> String {
    assert_eq!(p.open("record"), "record");
    p.pick("pick-file", name, bytes.to_vec());
    assert_eq!((p.state("record").as_str(), p.text("record", "digest")), ("record.ready", encode(&sha256(bytes)).trim_start_matches("0x").to_string()));
    p.act("RecordWork", &format!(r#"{{"label":"{label}"}}"#));
    assert_eq!(p.state("record"), "record-send", "{:?}", p.page("record"));
    last(p).id_hex()
}

fn sent(p: &mut Page) {
    assert_eq!(p.open("record-send"), "record-send", "{:?}", p.page("record-send"));
    p.act("SendBatch", "{}");
    assert_eq!((p.state("record-send").as_str(), p.state("record-go").as_str()), ("record-go", "record-kit"), "{:?}", p.page("record-go"));
}

fn items(v: &Value, k: &str) -> Vec<Value> {
    v.member(k).and_then(Value::as_arr).cloned().unwrap_or_default()
}

fn names(p: &Page, page: &str, k: &str) -> Vec<String> {
    items(&p.page(page), k).iter().map(|r| r.member("name").and_then(Value::as_str).unwrap_or("-").to_string()).collect()
}

fn kit(bytes: &[u8]) -> (Vec<(String, Vec<u8>)>, usize) {
    let pairs = zikaron_ledger::container::decode(bytes).expect("a kit in one file");
    let en = pairs.iter().cloned().collect();
    let zikaron_kit::v2::kit::KitVerdict::Ok { entries, .. } = zikaron_kit::v2::kit::verify_kit(&en) else { panic!("the kit law refuses it") };
    (pairs, entries)
}

#[test]
fn a_file_is_recorded_with_the_beginning_in_one_transaction_and_its_kit_is_given() {
    let _one = fast();
    let (mut p, chain) = made();
    let id = written(&mut p, "picture.png", WORK, "Sample picture");
    let e = p.whose().items.iter().filter_map(|b| book::check(b).ok()).find(|e| e.kind == Kind::History).expect("a record");
    let site = app::anchorx::history_body_for(&sha256(WORK), &app::anchorx::mode(), "Sample picture", None);
    assert_eq!(e.body, zikaron::json::parse(&zikaron::json::canon_bytes(&site)).expect("json"), "victim: one whose record a desktop reads as of another kind");
    assert_eq!(p.open("record-send"), "record-send");
    let page = p.page("record-send");
    assert_eq!((names(&p, "record-send", "items"), p.int("record-send", "entries"), page.member("genesis")), (vec!["Sample picture".to_string()], Some(2), Some(&Value::Bool(true))));
    assert!(chain.raws().is_empty());
    sent(&mut p);
    let mut ids: Vec<String> = p.whose().items.iter().map(|b| encode(&book::entry_id(b))).collect();
    let mut on_chain = chain.anchored();
    ids.sort();
    on_chain.sort();
    assert_eq!((chain.raws().len(), on_chain, p.whose().queue.items.len()), (1, ids, 0), "the beginning and the record go in one");
    assert_eq!(p.open("record-kit"), "record-kit");
    assert_eq!((p.text("record-kit", "record"), p.text("record-kit", "original"), p.text("record-kit", "tx").len(), p.int("record-kit", "at").is_some()), (id.clone(), "picture.png".to_string(), 66, true));
    p.act("ExportKit", r#"{"bare":false}"#);
    assert_eq!((p.state("record-kit").as_str(), p.int("record-kit", "entries"), p.int("record-kit", "files")), ("record-kit.made", Some(2), Some(1)), "{:?}", p.page("record-kit"));
    let (name, bytes) = p.given.last().cloned().expect("a file");
    assert_eq!((name, p.text("record-kit", "kit")), (format!("kit-{}.zkit", &encode(&sha256(WORK))[2..10]), p.text("record-kit", "kit")));
    let (pairs, entries) = kit(&bytes);
    assert_eq!((entries, pairs.iter().filter(|(_, b)| b == WORK).count()), (2, 1));
    p.act("save-again", "{}");
    assert_eq!((p.given.len(), &p.given.last().expect("again").1), (3, &bytes));
    assert_eq!(p.open("home"), "home");
    assert_eq!((names(&p, "home", "recent"), items(&p.page("home"), "pending").len(), p.int("home", "desktop")), (vec!["Sample picture".to_string()], 0, Some(0)));
    assert!(items(&p.page("home"), "recent")[0].member("at").and_then(Value::as_int).is_some());
}

#[test]
fn a_record_after_the_beginning_goes_alone_and_waits_on_the_home_page_until_then() {
    let _one = fast();
    let (mut p, chain) = made();
    written(&mut p, "a.png", b"a", "first");
    sent(&mut p);
    let id = written(&mut p, "b.png", b"b", "");
    assert_eq!(p.open("home"), "home");
    let waits = items(&p.page("home"), "pending");
    assert_eq!((waits.len(), waits[0].member("kind").and_then(Value::as_str), waits[0].member("record").and_then(Value::as_str), names(&p, "home", "pending")), (1, Some("work"), Some(id.as_str()), vec!["b.png".to_string()]), "without a name of its own it is called as its file");
    assert_eq!(p.open("record-kit"), "record-kit.not-anchored");
    p.open("home");
    p.act("send-all", "{}");
    assert_eq!(p.state("home"), "record-send");
    p.open("record-send");
    assert_eq!((p.int("record-send", "entries"), p.page("record-send").member("genesis").cloned()), (Some(1), Some(Value::Bool(false))));
    sent(&mut p);
    assert_eq!((chain.raws().len(), chain.anchored().len()), (2, 3));
    p.open("record");
    p.pick("pick-file", "c.png", b"c".to_vec());
    p.act("RecordWork", r#"{"label":"third"}"#);
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"a.example"}"#);
    p.open("home");
    p.act("send-all", "{}");
    assert_eq!(p.state("home"), "link-send", "records alone lead to their own page");
}

#[test]
fn a_site_gets_a_kit_without_the_file_and_the_visitor_may_keep_one_with_it() {
    let _one = fast();
    for (entry, of) in [(FROM_SITE, true), (FROM_SITE_BARE, false)] {
        let (mut p, _) = made();
        p.reload();
        p.start(entry, false);
        p.unlock();
        assert_eq!(p.state("unlock"), "record");
        written(&mut p, "poster.png", WORK, "Poster");
        let body = last(&p).body;
        let given = body.member("for").map(|f| ["app", "identity", "ref"].map(|k| f.member(k).and_then(Value::as_str).unwrap_or_default().to_string()));
        assert_eq!(given, of.then(|| ["sample".to_string(), p.text("zk", "identity"), "poster-7".to_string()]));
        sent(&mut p);
        p.open("record-kit");
        p.act("ExportKit", "{}");
        assert_eq!((p.state("record-kit").as_str(), p.int("record-kit", "files")), ("record-kit.made", Some(0)));
        let bare = p.given.last().cloned().expect("a kit");
        assert!(kit(&bare.1).0.iter().all(|(_, b)| b != WORK), "victim: a creator whose file reaches the site he did not mean to give it to");
        p.act("save-with-original", "{}");
        let whole = p.given.last().cloned().expect("another");
        assert_ne!(whole.0, bare.0, "one does not take the other's name");
        assert!(kit(&whole.1).0.iter().any(|(_, b)| b == WORK));
        assert_eq!((p.state("record-kit").as_str(), p.text("record-kit", "kit")), ("record-kit.made", bare.0));
    }
    let (mut p, _) = made();
    p.reload();
    p.start(&FROM_SITE.replace("poster-7", "a b"), false);
    p.unlock();
    p.open("record");
    p.pick("pick-file", "poster.png", WORK.to_vec());
    p.act("RecordWork", r#"{"label":"Poster"}"#);
    assert_eq!((p.state("record").as_str(), p.fault("record").as_str(), p.whose().items.len()), ("record.ready", "FaultWhatForCell", 1), "a number no record can carry is said, not left out");
}

#[test]
fn without_a_backup_or_money_a_record_stays_here_and_says_why() {
    let _one = fast();
    let mut p = Page::fresh();
    p.made();
    let chain = p.on_chain();
    let id = p.text("zk", "identity");
    chain.fund(&id, 1_000);
    written(&mut p, "a.png", WORK, "x");
    p.open("record-send");
    p.act("SendBatch", "{}");
    assert_eq!((p.state("record-send").as_str(), p.fault("record-send").as_str(), chain.raws().len()), ("record-send", "WNeedBackup", 0), "victim: one whose record is on the chain and whose ledger is lost with this browser");
    p.backed_up();
    p.open("record-send");
    assert_eq!(p.page("record-send").member("fee").and_then(|f| f.member("enough")), Some(&Value::Bool(false)));
    p.act("SendBatch", "{}");
    assert_eq!((p.state("record-send").as_str(), p.open("fund").as_str(), chain.raws().len()), ("fund", "fund", 0));
    chain.fund(&id, ETH);
    p.act("ReadChain", "{}");
    assert_eq!(p.state("fund"), "fund.arrived");
    sent(&mut p);
}

#[test]
fn a_file_over_the_limit_is_refused_with_the_limit_said_before_it_is_read() {
    let _one = fast();
    let (mut p, _) = made();
    p.open("record");
    let over = zikaron_web::records::FILE_MOST as u64 + 1;
    p.act("pick-file", &format!(r#"{{"file":{{"name":"film.mov","size":{over}}}}}"#));
    let f = p.page("record").member("fault").cloned().expect("a fault");
    assert_eq!((p.state("record").as_str(), f.member("what").and_then(Value::as_str), items(&f, "args")), ("record.unreadable", Some("WFileTooLarge"), vec![Value::Str("512 MB".into())]), "victim: one whose page dies under a film and does not say why");
    assert!(!p.step("pick-file", r#"{"file":{"name":"film.mov","size":12}}"#), "one within the limit has to be given");
    assert!(!p.step("RecordWork", r#"{"label":"x"}"#));
}

#[test]
fn a_file_too_large_for_a_kit_is_recorded_and_left_out_of_it() {
    let _one = fast();
    let (mut p, _) = made();
    let bytes = vec![7u8; zikaron_web::records::KIT_ORIGINAL_MOST + 1];
    p.open("record");
    let id = p.web.file("film.mov", bytes);
    assert!(p.step("pick-file", &format!(r#"{{"file":{id}}}"#)));
    let mut seen = Vec::new();
    p.until_noting(|p| p.state("record") == "record.ready", |p| seen.push(p.int("record", "percent").unwrap_or(0)));
    assert!(seen.windows(2).all(|w| w[0] <= w[1]) && seen.iter().any(|x| (1..100).contains(x)), "the page is drawn between the parts");
    assert_eq!(p.page("record").member("big"), Some(&Value::Bool(true)));
    p.act("RecordWork", r#"{"label":"film"}"#);
    sent(&mut p);
    assert_eq!(p.open("record-kit"), "record-kit.pick-original");
    p.act("ExportKit", r#"{"bare":true}"#);
    assert_eq!((p.state("record-kit").as_str(), p.int("record-kit", "files")), ("record-kit.made", Some(0)));
}

#[test]
fn no_kit_is_given_while_the_chain_has_more_than_the_ledger_here_or_was_not_read() {
    let _one = fast();
    let (mut p, chain) = made();
    written(&mut p, "a.png", WORK, "x");
    sent(&mut p);
    let older = p.kept.clone();
    written(&mut p, "b.png", b"b", "y");
    sent(&mut p);
    let mut q = Page::on(older);
    zikaron_vault::keybox::lock();
    q.now_ms = p.now_ms + BLOCK_SECS * 1000;
    q.chain = Some(chain.clone());
    q.start("null", false);
    q.unlock();
    q.open("home");
    let record = items(&q.page("home"), "recent")[0].member("record").and_then(Value::as_str).expect("one").to_string();
    q.step("Open", &format!(r#"{{"screen":"record-kit","args":{{"record":"{record}"}}}}"#));
    q.settle();
    assert_eq!(q.state("record-kit"), "record-kit.pick-original");
    chain.bend(|_| Some(Say::Cut));
    q.act("ExportKit", r#"{"bare":true}"#);
    assert_eq!((q.state("record-kit").as_str(), q.given.len()), ("record-kit.unread", 0));
    chain.straight();
    q.act("refresh", "{}");
    assert_eq!((q.state("record-kit").as_str(), q.int("record-kit", "newer"), q.given.len()), ("record-kit.behind", Some(1), 0), "victim: one who hands over a kit of a ledger he has already written past");
    assert!(q.web.may_write().is_err());
}

#[test]
fn the_file_is_asked_for_again_after_a_reload_and_another_is_not_taken_for_it() {
    let _one = fast();
    let (mut p, _) = made();
    written(&mut p, "a.png", WORK, "x");
    sent(&mut p);
    let kept: usize = p.kept.values().map(Vec::len).sum();
    assert!(p.kept.values().all(|b| !b.windows(WORK.len()).any(|w| w == WORK)) && kept < 200_000, "the file stays with its owner");
    p.reload();
    p.start("null", false);
    p.unlock();
    p.open("home");
    let id = items(&p.page("home"), "recent")[0].member("record").and_then(Value::as_str).expect("one").to_string();
    p.step("Open", &format!(r#"{{"screen":"record-kit","args":{{"record":"{id}"}}}}"#));
    p.settle();
    assert_eq!((p.state("record-kit").as_str(), p.int("record-kit", "at").is_some()), ("record-kit.pick-original", true));
    p.pick("pick-original", "other.png", b"something else".to_vec());
    assert_eq!(p.state("record-kit"), "record-kit.mismatch", "victim: one who gets a kit that refuses its own file");
    p.act("ExportKit", r#"{"bare":false}"#);
    assert_eq!((p.state("record-kit").as_str(), p.given.len()), ("record-kit.pick-original", 1));
    p.pick("pick-original", "a.png", WORK.to_vec());
    assert_eq!((p.state("record-kit").as_str(), p.text("record-kit", "original").as_str()), ("record-kit", "a.png"));
    p.takes = false;
    p.act("ExportKit", r#"{"bare":false}"#);
    assert_eq!((p.state("record-kit").as_str(), p.fault("record-kit").as_str()), ("record-kit", "WAllowDownload"));
    p.takes = true;
    p.act("ExportKit", r#"{"bare":false}"#);
    assert_eq!((p.state("record-kit").as_str(), p.int("record-kit", "files")), ("record-kit.made", Some(1)));
}

#[test]
fn a_page_closed_on_the_way_goes_on_with_the_same_transaction_and_ends_at_the_kit() {
    let _one = fast();
    let (mut p, chain) = made();
    written(&mut p, "a.png", WORK, "x");
    chain.mines(false);
    p.open("record-send");
    assert!(p.step("SendBatch", "{}"));
    let watch = chain.clone();
    p.until(|_| watch.raws().len() == 1);
    p.reload();
    p.start("null", false);
    p.open("unlock");
    assert!(p.step("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#)));
    p.until(|p| p.web.may_write().is_ok());
    assert!(p.step("Open", r#"{"screen":"record-go","args":{}}"#));
    assert_eq!((p.state("record-go").as_str(), p.text("record-go", "at").as_str()), ("record-go", "wait"));
    chain.mines(true);
    p.settle();
    let mut all = chain.raws();
    all.dedup();
    assert_eq!((p.state("record-go").as_str(), all.len()), ("record-kit", 1), "victim: one who pays twice for one record");
    chain.bend(|a| (a.method == "eth_sendRawTransaction").then(|| Say::Err(-32000, "transaction underpriced".into())));
    written(&mut p, "b.png", b"b", "y");
    p.open("record-send");
    p.act("SendBatch", "{}");
    assert_eq!((p.state("record-go").as_str(), p.whose().queue.items.len()), ("record-go.refused", 1));
    chain.straight();
    p.open("record-go");
    p.act("SendBatch", "{}");
    assert_eq!(p.state("record-go"), "record-kit");
}

#[test]
fn what_only_the_desktop_sends_is_counted_apart_and_never_said_to_wait_here() {
    let _one = fast();
    let (mut p, chain) = made();
    written(&mut p, "a.png", WORK, "x");
    sent(&mut p);
    p.reload();
    p.start("null", false);
    p.unlock();
    let shelf = zikaron_web::Shelf::new(p.kept.clone(), random);
    let mut who = p.whose();
    let first = who.items.iter().filter_map(|b| book::check(b).ok()).find(|e| e.kind == Kind::History).expect("one").id_hex();
    let s = |x: &str| Value::Str(x.into());
    who.write(&shelf, "annotation", Value::Obj(vec![("note_md".into(), s("a note")), ("subject".into(), s(&first))]), NOW).expect("a note");
    let next = encode(&zikaron::cryptox::address_of_privkey(&[0x55; 32]).expect("a key"));
    who.write(&shelf, "history", zikaron_web::records::work_body(&sha256(b"b"), "before the change of key", None), NOW).expect("a record");
    who.write(&shelf, "succession", Value::Obj(vec![("effective".into(), Value::Int(0)), ("kind".into(), s("handover")), ("statement_md".into(), s("")), ("to".into(), s(&next))]), NOW).expect("a change of key");
    zikaron_vault::keybox::put(&zikaron_web::who::vault(&shelf), &zikaron_vault::places::key_slot_for(zikaron_vault::places::ACCOUNT, &next), &[0x55; 32]).expect("the next key");
    who.office.current = zikaron::cryptox::address_of_privkey(&[0x55; 32]).expect("a key");
    who.write(&shelf, "history", zikaron_web::records::work_body(&sha256(b"c"), "after the change of key", None), NOW).expect("a record of the next key");
    shelf.leave();
    shelf.landed(true);
    let kept = shelf.keys().into_iter().map(|k| (k.clone(), shelf.get(&k).expect("bytes"))).collect();
    let mut q = Page::on(kept);
    q.now_ms = p.now_ms;
    q.chain = Some(chain.clone());
    q.start("null", false);
    q.unlock();
    q.open("home");
    assert_eq!((names(&q, "home", "pending"), q.int("home", "desktop")), (vec!["before the change of key".to_string()], Some(3)), "victim: one who waits for entries this page will never send");
    let before = chain.anchored().len();
    q.act("send-all", "{}");
    assert_eq!(q.state("home"), "record-send");
    sent(&mut q);
    assert_eq!(chain.anchored().len() - before, 1);
    q.open("home");
    assert_eq!((items(&q.page("home"), "pending").len(), q.int("home", "desktop")), (0, Some(3)));
    assert_eq!(q.open("record-send"), "home");
}

fn shown(p: &mut Page, id: &str) {
    assert!(p.step("Open", &format!(r#"{{"screen":"record-kit","args":{{"record":"{id}"}}}}"#)));
}

fn records_in(kit: &[u8]) -> Vec<String> {
    let pairs = zikaron_ledger::container::decode(kit).expect("a kit in one file");
    pairs.iter().filter_map(|(_, b)| book::check(b).ok()).filter(|e| e.kind == Kind::History).map(|e| e.id_hex()).collect()
}

fn two_on_the_chain() -> (Page, Ground, [String; 2]) {
    let (mut p, chain) = made();
    let a = written(&mut p, "a.png", b"a", "first");
    sent(&mut p);
    let b = written(&mut p, "b.png", b"b", "second");
    sent(&mut p);
    (p, chain, [a, b])
}

#[test]
fn of_two_records_that_wait_only_the_one_not_yet_on_the_chain_is_sent() {
    let _one = fast();
    let (mut p, chain) = made();
    let a = written(&mut p, "a.png", b"a", "first");
    let older = p.kept.clone();
    sent(&mut p);
    let mut q = Page::on(older);
    zikaron_vault::keybox::lock();
    q.now_ms = p.now_ms + BLOCK_SECS * 1000;
    q.chain = Some(chain.clone());
    q.start("null", false);
    q.unlock();
    let b = written(&mut q, "b.png", b"b", "second");
    assert_eq!(q.whose().queue.items.len(), 3, "the beginning and both records wait here");
    sent(&mut q);
    let on_chain = chain.anchored();
    assert!(on_chain.contains(&a) && on_chain.contains(&b), "victim: one told his record is on the chain when it was never sent");
    assert_eq!((on_chain.len(), chain.raws().len(), q.whose().queue.items.len()), (3, 2, 0), "and what is there is not paid for twice");
    assert_eq!((q.open("record-kit").as_str(), q.text("record-kit", "record")), ("record-kit", b));
}

#[test]
fn a_kit_asked_for_is_given_on_its_own_page_or_not_at_all() {
    let _one = fast();
    let (mut p, _, [a, b]) = two_on_the_chain();
    let digest = |id: &str| [(&a, b"a"), (&b, b"b")].into_iter().find(|(x, _)| x.as_str() == id).map(|(_, w)| encode(&sha256(w))[2..10].to_string()).expect("one of the two");
    for beats in 0..12 {
        shown(&mut p, &a);
        p.settle();
        let before = p.given.len();
        assert!(p.step("ExportKit", r#"{"bare":true}"#));
        for _ in 0..beats {
            let t = p.web.tick(p.now_ms);
            p.beat(t);
        }
        shown(&mut p, &b);
        p.settle();
        for (name, bytes) in &p.given[before..] {
            assert_eq!((records_in(bytes), name), (vec![a.clone()], &format!("kit-{}.zkit", digest(&a))), "victim: one who hands over the kit of another record under this one's name");
        }
        assert_eq!((p.text("record-kit", "record"), p.state("record-kit").contains("made")), (b.clone(), false), "after {beats} beats: this page made none");
        p.act("ExportKit", r#"{"bare":true}"#);
        assert_eq!((records_in(&p.given.last().expect("a kit").1), p.state("record-kit").as_str()), (vec![b.clone()], "record-kit.made"));
    }
}

#[test]
fn a_record_sent_in_the_background_does_not_change_the_page_of_another() {
    let _one = fast();
    let (mut p, _) = made();
    let a = written(&mut p, "a.png", b"a", "first");
    sent(&mut p);
    let b = written(&mut p, "b.png", b"b", "second");
    p.open("record-send");
    assert!(p.step("SendBatch", "{}"));
    shown(&mut p, &a);
    p.settle();
    assert!(p.whose().queue.items.is_empty(), "the other one landed meanwhile");
    assert_eq!(p.text("record-kit", "record"), a);
    p.act("ExportKit", r#"{"bare":true}"#);
    assert_eq!((p.state("record-kit").as_str(), records_in(&p.given.last().expect("a kit").1)), ("record-kit.made", vec![a]), "victim: one who asks for the kit on the page and is given the other's");
    assert_eq!(p.open("record-go"), "record-kit");
    p.open("record-kit");
    assert_eq!(p.text("record-kit", "record"), b, "without a record named, the last one sent");
}

#[test]
fn a_record_on_its_way_ends_at_its_kit_though_links_wait_too() {
    let _one = fast();
    let (mut p, chain) = made();
    let id = written(&mut p, "a.png", WORK, "x");
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"a.example"}"#);
    chain.mines(false);
    p.open("record-send");
    assert!(p.step("SendBatch", "{}"));
    let watch = chain.clone();
    p.until(|_| watch.raws().len() == 1);
    p.reload();
    p.start("null", false);
    p.open("unlock");
    assert!(p.step("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#)));
    p.until(|p| p.web.may_write().is_ok());
    assert!(p.step("Open", r#"{"screen":"record-go","args":{}}"#));
    assert_eq!(p.state("record-go"), "record-go", "victim: one whose record is on its way and who is shown links instead");
    chain.mines(true);
    p.settle();
    assert_eq!((p.state("record-go").as_str(), p.open("record-kit").as_str(), p.text("record-kit", "record")), ("record-kit", "record-kit.pick-original", id));
    p.open("home");
    assert_eq!(items(&p.page("home"), "pending").len(), 1, "the link still waits");
}

#[test]
fn a_record_opened_while_the_home_page_still_reads_says_when_it_was_anchored() {
    let _one = fast();
    let (mut p, _) = made();
    let id = written(&mut p, "a.png", WORK, "x");
    sent(&mut p);
    p.reload();
    p.start("null", false);
    p.unlock();
    assert!(p.step("Open", r#"{"screen":"home","args":{}}"#));
    shown(&mut p, &id);
    p.settle();
    assert_eq!((p.state("record-kit").as_str(), p.int("record-kit", "at").is_some(), p.text("record-kit", "tx").len()), ("record-kit.pick-original", true, 66), "victim: one whose record stands and whose page has no date for it");
}
