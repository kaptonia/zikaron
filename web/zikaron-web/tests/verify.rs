mod common;

use common::ground::{Ground, Say, ETH};
use common::*;
use zikaron::json::Value;
use zikaron_ledger::{container, grantfile, names};

const WORK: &[u8] = b"the bytes of a picture";

fn recorded(on_chain: bool) -> (Vec<u8>, Ground, u64) {
    let mut p = Page::fresh();
    p.made();
    p.backed_up();
    let g = p.on_chain();
    g.fund(&p.text("zk", "identity"), ETH);
    p.open("record");
    p.pick("pick-file", "a.png", WORK.to_vec());
    p.act("RecordWork", r#"{"label":"Sample"}"#);
    if !on_chain {
        let w = p.whose();
        let id = w.items.iter().filter_map(|b| zikaron_ledger::book::check(b).ok()).max_by_key(|e| e.seq).expect("one").id_hex();
        let on = zikaron_ledger::anchoredon::AnchoredOn { chain_id: 1, from_block: 1, registry: zikaron_web::deploy::ROWS[0].registry.to_ascii_lowercase() };
        let kit = zikaron_web::records::kit_of(&w.items, zikaron_web::records::Pick { record: &id, anchored_on: on, anchors: Vec::new(), original: Some(("a.png", WORK)) }).unwrap_or_else(|t| panic!("{t:?}")).0;
        return (kit, g, p.now_ms);
    }
    p.open("record-send");
    p.act("SendBatch", "{}");
    p.open("record-kit");
    p.act("ExportKit", r#"{"bare":false}"#);
    (p.given.last().expect("a kit").1.clone(), g, p.now_ms)
}

fn visitor(g: &Ground, now_ms: u64) -> Page {
    zikaron_vault::keybox::lock();
    let mut q = Page::on(Default::default());
    q.now_ms = now_ms;
    q.chain = Some(g.clone());
    q.start("null", false);
    assert_eq!(q.open("verify"), "verify");
    q
}

fn verified(q: &mut Page, kit: &[u8]) -> String {
    q.open("verify");
    q.pick("pick-kit", "a.zkit", kit.to_vec());
    assert_eq!(q.state("verify"), "verify.picked");
    assert!(q.step("VerifyWork", "{}"));
    assert_eq!(q.state("verify"), "verify.checking");
    q.settle();
    q.state("verify")
}

fn cells(q: &Page, list: &str, k: &str) -> Vec<String> {
    let said = |v: &Value| match v {
        Value::Str(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Int(n) => n.to_string(),
        _ => "-".into(),
    };
    q.page("verify").member(list).and_then(Value::as_arr).cloned().unwrap_or_default().iter().map(|r| r.member(k).map_or("?".into(), &said)).collect()
}

fn read(q: &Page, page: &str) -> String {
    q.page(page).member("read").and_then(|r| r.member("state")).and_then(Value::as_str).unwrap_or("-").to_string()
}

fn repacked(kit: &[u8], change: impl Fn(&mut Vec<(String, Vec<u8>)>)) -> Vec<u8> {
    let mut pairs = container::decode(kit).expect("pairs");
    change(&mut pairs);
    container::encode(&pairs)
}

#[test]
fn a_kit_is_checked_without_an_identity_and_the_chain_says_when() {
    let _one = fast();
    let (kit, g, now) = recorded(true);
    let mut q = visitor(&g, now);
    assert_eq!(verified(&mut q, &kit), "verify.good", "{:?}", q.page("verify"));
    assert_eq!((cells(&q, "records", "name"), cells(&q, "records", "original"), cells(&q, "records", "anchored"), read(&q, "verify").as_str()), (vec!["Sample".to_string()], vec!["true".into()], vec!["yes".into()], "agreed"));
    assert!(cells(&q, "records", "at")[0].parse::<u64>().is_ok_and(|t| t > 1_700_000_000));
    q.pick("pick-compare", "b.png", b"another picture".to_vec());
    assert_eq!((q.state("verify").as_str(), q.text("verify", "compare").as_str()), ("verify.good", "miss"));
    q.pick("pick-compare", "a.png", WORK.to_vec());
    assert_eq!((q.text("verify", "compare").as_str(), q.text("verify", "file").as_str()), ("hit", "a.png"));
    q.act("VerifyWork", "{}");
    assert_eq!((q.state("verify").as_str(), q.text("verify", "compare").as_str()), ("verify.good", "hit"));
    assert!(q.kept.is_empty(), "nothing of it is kept");
}

#[test]
fn one_place_is_said_to_be_alone_and_two_apart_or_none_never_say_it_is_on_the_chain() {
    let _one = fast();
    let (kit, g, now) = recorded(true);
    let mut q = visitor(&g, now);
    g.bend(|a| (a.node == 1).then_some(Say::Cut));
    assert_eq!((verified(&mut q, &kit).as_str(), read(&q, "verify").as_str(), cells(&q, "records", "anchored")), ("verify.good", "single", vec!["yes".to_string()]));
    g.bend(|a| (a.node == 1 && a.method == "eth_getLogs").then(|| Say::Ok("[]".into())).or((a.node == 2).then_some(Say::Cut)));
    q.act("VerifyWork", "{}");
    assert_eq!((read(&q, "verify").as_str(), cells(&q, "records", "anchored")), ("disagree", vec!["unread".to_string()]), "victim: one told no by a node that hides it, or yes by one that makes it up");
    g.bend(|_| Some(Say::Cut));
    q.act("VerifyWork", "{}");
    assert_eq!((q.state("verify").as_str(), read(&q, "verify").as_str(), cells(&q, "records", "anchored")), ("verify.good", "down", vec!["unread".to_string()]));
}

#[test]
fn a_kit_that_is_not_whole_says_what_is_wrong_with_it() {
    let _one = fast();
    let (kit, g, now) = recorded(true);
    let mut q = visitor(&g, now);
    let other = repacked(&kit, |p| p.iter_mut().filter(|(n, _)| n == "files/a.png").for_each(|(_, b)| *b = b"another picture!!!!!!!!!".to_vec()));
    assert_eq!((verified(&mut q, &other).as_str(), cells(&q, "wrong", "what"), cells(&q, "wrong", "detail")), ("verify.bad", vec!["original".to_string()], vec!["E_KIT_FILE".to_string()]), "victim: one handed a kit with another picture in it");
    let forged = repacked(&kit, |p| {
        p.iter_mut().filter(|(n, _)| n.starts_with(names::ENTRIES_DIR)).for_each(|(_, b)| {
            let at = b.windows(6).position(|w| w == b"Sample").unwrap_or(b.len());
            b.iter_mut().skip(at).take(1).for_each(|c| *c = b'T');
        });
    });
    assert_eq!((verified(&mut q, &forged).as_str(), cells(&q, "wrong", "what").contains(&"other".to_string())), ("verify.bad", true));
    let cut = kit[..kit.len() - 20].to_vec();
    assert_eq!((verified(&mut q, &cut).as_str(), cells(&q, "wrong", "what")), ("verify.bad", vec!["other".to_string()]));
    q.pick("pick-kit", "a.zkit", b"a picture".to_vec());
    assert_eq!(q.state("verify"), "verify.not-record");
    assert!(!q.step("VerifyWork", "{}"));
    q.pick("pick-kit", "a.zkit", b"zikaron-kit-addressed\nxxxx".to_vec());
    assert_eq!((q.state("verify").as_str(), q.fault("verify").as_str()), ("verify.not-record", "WKitSealed"));
}

#[test]
fn a_record_not_on_the_chain_is_told_from_one_the_chain_was_not_asked_about() {
    let _one = fast();
    let (kit, g, now) = recorded(false);
    let mut q = visitor(&g, now);
    assert_eq!((verified(&mut q, &kit).as_str(), cells(&q, "records", "anchored"), read(&q, "verify").as_str()), ("verify.good", vec!["no".to_string()], "agreed"));
    let elsewhere = repacked(&kit, |p| {
        p.iter_mut().filter(|(n, _)| n == names::MANIFEST).for_each(|(_, b)| *b = String::from_utf8_lossy(b).replace(r#""chainId":1,"#, r#""chainId":10,"#).into_bytes());
    });
    assert_eq!((verified(&mut q, &elsewhere).as_str(), cells(&q, "records", "anchored"), q.fault("verify").as_str()), ("verify.good", vec!["unread".to_string()], "WChainNotServed"), "victim: one told a record on another chain is on none");
    let another = repacked(&kit, |p| {
        let (ours, theirs) = (zikaron_web::deploy::ROWS[0].registry.to_ascii_lowercase(), format!("0x{}", "11".repeat(20)));
        p.iter_mut().filter(|(n, _)| n == names::MANIFEST).for_each(|(_, b)| *b = String::from_utf8_lossy(b).replace(&ours, &theirs).into_bytes());
    });
    assert_eq!((verified(&mut q, &another).as_str(), cells(&q, "records", "anchored"), q.fault("verify").as_str()), ("verify.good", vec!["unread".to_string()], "WOtherRegistry"), "nor one put on another contract of the same chain");
    let entry = container::decode(&kit).expect("pairs").into_iter().find(|(n, b)| n.starts_with(names::ENTRIES_DIR) && b.windows(6).any(|w| w == b"Sample")).expect("the record").1;
    assert_eq!((verified(&mut q, &entry).as_str(), cells(&q, "records", "anchored"), q.fault("verify").as_str()), ("verify.good", vec!["unread".to_string()], "NotAlone"), "one entry alone names no ledger to ask about");
}

fn grant(p: &mut Page, until: u64) -> (Vec<u8>, Vec<u8>) {
    let shelf = zikaron_web::Shelf::new(p.kept.clone(), random);
    let mut who = p.whose();
    let s = |x: &str| Value::Str(x.into());
    let body = Value::Obj(vec![
        ("grantee".into(), s(&format!("0x{}", "44".repeat(20)))),
        ("revocation".into(), Value::Obj(vec![("at".into(), s(&zikaron_web::deploy::ROWS[0].revocations.to_ascii_lowercase())), ("chain".into(), Value::Int(1))])),
        ("terms".into(), s(&format!("0x{}", "71".repeat(32)))),
        ("window".into(), Value::Obj(vec![("from".into(), Value::Int(1)), ("to".into(), Value::Int(until))])),
        ("work".into(), s(&format!("0x{}", "72".repeat(32)))),
    ]);
    let id = who.write(&shelf, "grant", body, NOW).expect("a grant");
    let hop = who.items.iter().find(|b| zikaron::hexfmt::encode(&zikaron_ledger::book::entry_id(b)) == id).expect("it").clone();
    let code = zikaron_kit::v2::doc::badge_encode(&[hop.clone()]).expect("a code");
    let parts = grantfile::Parts { hops: vec![hop.clone()], ledger: who.items.clone(), root: Some(who.id.clone()), code, ..Default::default() };
    (hop, grantfile::lay(parts).unwrap_or_else(|e| panic!("{e:?}")).0)
}

fn key_of(words: &[String]) -> [u8; 32] {
    let e = zikaron_vault::words::entropy_of(&words.join(" ")).expect("words");
    zikaron_vault::words::derive(&e, &zikaron_vault::family::path(zikaron_vault::roles::Role::Author)).expect("a key")
}

#[test]
fn a_grant_is_checked_from_its_file_or_its_code() {
    let _one = fast();
    let mut p = Page::fresh();
    let words = p.made();
    let g = p.on_chain();
    let (hop, file) = grant(&mut p, NOW + 100_000_000);
    let key = key_of(&words);
    let id = p.whose().id;
    for e in [&p.whose().items[0], &hop] {
        g.anchors(&key, e, false);
    }
    let code = String::from_utf8(zikaron_kit::v2::doc::badge_encode(&[hop.clone()]).expect("a code").into_bytes()).expect("text");
    let mut q = visitor(&g, p.now_ms);
    assert_eq!(q.open("verify-grant"), "verify-grant");
    let checks = |q: &Page| q.page("verify-grant").member("checks").and_then(Value::as_arr).cloned().unwrap_or_default().iter().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>().join(" ");
    q.pick("pick-grant", "a.zkgrant", file.clone());
    assert_eq!((q.state("verify-grant").as_str(), checks(&q).as_str(), read(&q, "verify-grant").as_str()), ("verify-grant.live", "pass pass pass pass pass pass", "agreed"), "{:?}", q.page("verify-grant"));
    assert_eq!((q.text("verify-grant", "file").as_str(), q.text("verify-grant", "grantor"), q.int("verify-grant", "until")), ("a.zkgrant", id, Some(NOW + 100_000_000)));
    q.act("CheckPayload", &format!(r#"{{"code":" {} {} "}}"#, &code[..40], &code[40..]));
    assert_eq!((q.state("verify-grant").as_str(), q.page("verify-grant").member("file")), ("verify-grant.undecided", Some(&Value::Null)), "a code alone carries no ledger");
    assert_eq!(checks(&q), "pass pass open pass pass pass");
    for (given, want) in [("hello", "not-grant"), ("", "not-grant")] {
        q.act("CheckPayload", &format!(r#"{{"code":"{given}"}}"#));
        assert_eq!(q.state("verify-grant"), format!("verify-grant.{want}"));
    }
    let forged = {
        let text = String::from_utf8(hop.clone()).expect("text");
        zikaron_kit::b64::encode(text.replace(&"71".repeat(32), &"73".repeat(32)).as_bytes())
    };
    q.act("CheckPayload", &format!(r#"{{"code":"zikaron-grant:{forged}"}}"#));
    assert_eq!(q.state("verify-grant"), "verify-grant.bad-sig", "victim: one who relies on terms the issuer never signed");
    q.open("verify");
    q.pick("pick-kit", "a.zkit", file.clone());
    q.act("VerifyWork", "{}");
    assert_eq!((q.state("verify").as_str(), q.open("verify-grant").as_str()), ("verify-grant", "verify-grant.live"), "a grant file given as a kit is judged as what it is");
    g.bend(|_| Some(Say::Cut));
    q.pick("pick-grant", "a.zkgrant", file.clone());
    assert_eq!((q.state("verify-grant").as_str(), read(&q, "verify-grant").as_str()), ("verify-grant.unread", "down"));
    g.straight();
    g.revokes(&key, b"a withdrawal", &zikaron_ledger::book::entry_id(&hop));
    q.now_ms += 60_000;
    q.act("refresh", "{}");
    assert_eq!((q.state("verify-grant").as_str(), checks(&q).ends_with("fail")), ("verify-grant.revoked", true), "victim: one who relies on a grant taken back");
}

#[test]
fn locking_leaves_a_check_under_way_to_end() {
    let _one = fast();
    let mut p = Page::fresh();
    p.made();
    p.backed_up();
    let g = p.on_chain();
    g.fund(&p.text("zk", "identity"), ETH);
    p.open("record");
    p.pick("pick-file", "a.png", WORK.to_vec());
    p.act("RecordWork", r#"{"label":"Sample"}"#);
    p.open("record-send");
    p.act("SendBatch", "{}");
    p.open("record-kit");
    p.act("ExportKit", r#"{"bare":false}"#);
    let kit = p.given.last().expect("a kit").1.clone();
    p.open("verify");
    p.pick("pick-kit", "a.zkit", kit);
    assert!(p.step("VerifyWork", "{}"));
    let t = p.web.tick(p.now_ms);
    assert!(!t.ask.is_empty(), "it asks");
    assert!(p.step("Open", r#"{"screen":"settings","args":{}}"#) && p.step("Lock", "{}"));
    p.beat(t);
    p.settle();
    assert_eq!((p.flag("unlocked"), p.state("verify").as_str()), (false, "verify.good"), "victim: one who waits on a page that never ends");
    assert!(p.page("record-kit").member("original").is_some());
    assert_eq!(p.open("record-kit"), "unlock");
}

fn block_by_number(a: &common::ground::Ask) -> bool {
    a.method == "eth_getBlockByNumber" && a.params.as_arr().and_then(|p| p.first()).and_then(Value::as_str).is_some_and(|n| n.starts_with("0x"))
}

#[test]
fn a_time_only_one_place_gave_is_said_to_be_alone() {
    let _one = fast();
    let (kit, g, now) = recorded(true);
    let mut q = visitor(&g, now);
    g.bend(|a| (a.node == 1 && block_by_number(a)).then(|| Say::Ok("null".into())));
    assert_eq!((verified(&mut q, &kit).as_str(), read(&q, "verify").as_str(), cells(&q, "records", "anchored")), ("verify.good", "single", vec!["yes".to_string()]), "victim: one shown a date as agreed on that a single node gave");
    let silent = |q: &Page| q.page("verify").member("read").and_then(|r| r.member("silent")).and_then(Value::as_arr).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect::<Vec<_>>()).unwrap_or_default();
    assert_eq!(silent(&q), ["b.example"], "and which one did not");
    g.straight();
    q.act("VerifyWork", "{}");
    assert_eq!((read(&q, "verify").as_str(), silent(&q).len()), ("agreed", 0));
}

#[test]
fn what_one_place_alone_said_is_asked_again_and_not_kept() {
    let _one = fast();
    let (kit, g, now) = recorded(true);
    let mut q = visitor(&g, now);
    verified(&mut q, &kit);
    let honest = cells(&q, "records", "at");
    let mut q = visitor(&g, now);
    g.bend(|a| {
        if a.node == 1 {
            return Some(Say::Cut);
        }
        let Say::Ok(said) = a.said else { return None };
        block_by_number(a).then(|| Say::Ok(said.replace(r#""timestamp":"0x6"#, r#""timestamp":"0x5"#)))
    });
    assert_eq!((verified(&mut q, &kit).as_str(), read(&q, "verify").as_str()), ("verify.good", "single"));
    assert_ne!(cells(&q, "records", "at"), honest, "the one node makes the date up");
    g.straight();
    q.act("VerifyWork", "{}");
    assert_eq!((read(&q, "verify").as_str(), cells(&q, "records", "at")), ("agreed", honest), "victim: one shown a made-up date as agreed on, because this page heard it before");
}

#[test]
fn a_file_being_compared_is_compared_though_another_page_opens_or_it_is_locked() {
    let _one = fast();
    let mut p = Page::fresh();
    p.made();
    p.backed_up();
    let g = p.on_chain();
    g.fund(&p.text("zk", "identity"), ETH);
    p.open("record");
    p.pick("pick-file", "a.png", WORK.to_vec());
    p.act("RecordWork", r#"{"label":"Sample"}"#);
    p.open("record-send");
    p.act("SendBatch", "{}");
    p.open("record-kit");
    p.act("ExportKit", r#"{"bare":false}"#);
    let kit = p.given.last().expect("a kit").1.clone();
    for leave in ["record", "lock"] {
        if leave == "lock" {
            p.open("home");
        }
        assert_eq!(verified(&mut p, &kit), "verify.good");
        let id = p.web.file("film.mov", vec![1; 20 << 20]);
        assert!(p.step("pick-compare", &format!(r#"{{"file":{id}}}"#)));
        let t = p.web.tick(p.now_ms);
        p.beat(t);
        if leave == "lock" {
            assert!(p.step("Open", r#"{"screen":"settings","args":{}}"#) && p.step("Lock", "{}"));
        } else {
            assert!(p.step("Open", r#"{"screen":"record","args":{}}"#));
        }
        p.settle();
        assert_eq!((p.text("verify", "file").as_str(), p.text("verify", "compare").as_str()), ("film.mov", "miss"), "victim: one who waits for a comparison that was dropped without a word: {leave}");
    }
}
