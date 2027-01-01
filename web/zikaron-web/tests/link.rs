mod common;

use common::ground::{Ground, Say, BLOCK_SECS, ETH};
use common::*;
use zikaron::cryptox::address_of_privkey;
use zikaron::hexfmt::encode;
use zikaron::json::Value;
use zikaron_ledger::book;
use zikaron_ledger::face::Consent;

const SITE_KEY: [u8; 32] = [7; 32];
const PAY_KEY: [u8; 32] = [9; 32];

fn consent(root: &str, key: &[u8; 32], role: &str) -> String {
    let address = address_of_privkey(key).expect("a key");
    let sig = zikaron_face::consent::sign(key, root, &encode(&address), role).expect("signed");
    let root = zikaron::hexfmt::decode(root).and_then(|b| b.try_into().ok()).expect("a root");
    Consent { root, address, role: role.into(), sig }.text()
}

fn entry(accounts: &[&str], consents: &[String]) -> String {
    let list = |xs: Vec<String>| xs.iter().map(|x| format!("\"{x}\"")).collect::<Vec<_>>().join(",");
    format!(r#"{{"do":"link","accounts":[{}],"consents":[{}],"ref":null,"back":"ok"}}"#, list(accounts.iter().map(|a| a.to_string()).collect()), list(consents.to_vec()))
}

fn made() -> (Page, Ground, String) {
    let mut p = Page::fresh();
    p.made();
    p.backed_up();
    let chain = p.on_chain();
    let id = p.text("zk", "identity");
    chain.fund(&id, ETH);
    (p, chain, id)
}

fn again(p: &mut Page, entry: &str) {
    p.reload();
    p.start(entry, false);
    p.unlock();
}

fn four(p: &mut Page, id: &str) {
    again(p, &entry(&["youtube:a channel", "web:creator.example"], &[consent(id, &SITE_KEY, "nedavah"), consent(id, &PAY_KEY, "payout")]));
}

fn rows(p: &Page, page: &str, field: &str) -> Vec<String> {
    let t = |v: &Value, k: &str| v.member(k).and_then(Value::as_str).unwrap_or("-").to_string();
    p.page(page).member(field).and_then(Value::as_arr).cloned().unwrap_or_default().iter().map(|r| format!("{} {} {} {}", t(r, "kind"), t(r, "role"), t(r, "handle"), t(r, "state"))).collect()
}

fn bads(p: &Page, field: &str) -> Vec<String> {
    p.page("link-form").member(field).and_then(Value::as_arr).cloned().unwrap_or_default().iter().map(|r| r.member("bad").and_then(Value::as_str).unwrap_or("-").to_string()).collect()
}

fn fee(p: &Page, k: &str) -> Value {
    p.page("link-send").member("fee").and_then(|f| f.member(k)).cloned().unwrap_or(Value::Null)
}

fn hashes(p: &Page) -> usize {
    p.page("link-done").member("hashes").and_then(Value::as_arr).map(Vec::len).unwrap_or(99)
}

fn send(p: &mut Page) {
    assert_eq!(p.open("link-send"), "link-send", "{:?}", p.page("link-send"));
    assert!(p.step("SendBatch", "{}"));
    assert_eq!(p.state("link-send"), "link-go");
    assert!(p.step("Open", r#"{"screen":"link-go","args":{}}"#));
}

#[test]
fn a_new_identity_links_four_in_six_transactions_after_one_agreement() {
    let _one = fast();
    let (mut p, chain, id) = made();
    four(&mut p, &id);
    assert_eq!(p.state("unlock"), "link-form");
    assert_eq!(p.open("link-form"), "link-form.from-site");
    assert_eq!((bads(&p, "accounts"), bads(&p, "items")), (vec!["-".to_string(); 2], vec!["-".to_string(); 2]));
    let before = p.whose().items.len();
    p.act("face-write", "{}");
    assert_eq!((p.state("link-form").as_str(), p.whose().items.len(), p.whose().plan.0.len()), ("link-send", before, 4), "victim: one whose link is signed before the chain holds his home, and never stands");
    assert_eq!(p.open("link-send"), "link-send");
    assert_eq!(rows(&p, "link-send", "txs"), ["genesis - - wait", "home - - wait", "account - a channel wait", "account - creator.example wait", "bind nedavah - wait", "bind payout - wait"]);
    assert_eq!((fee(&p, "enough"), fee(&p, "gap")), (Value::Bool(true), Value::Str("0 ETH".into())));
    assert!(chain.raws().is_empty(), "an estimate sends nothing");
    send(&mut p);
    assert!(p.flag("flying"));
    let watch = chain.clone();
    p.until(|p| p.whose().items.len() > 2 || p.state("link-go") == "link-done");
    assert!(watch.anchored().len() >= 2, "victim: one whose link was signed while the home was still on its way");
    p.settle();
    assert_eq!(p.state("link-go"), "link-done", "{:?}", p.page("link-go"));
    assert_eq!(p.open("link-done"), "link-done");
    assert_eq!((hashes(&p), p.int("link-done", "sent"), rows(&p, "link-done", "rows").len()), (6, Some(6), 6));
    assert!(!p.flag("flying"));
    let w = p.whose();
    assert_eq!((chain.raws().len(), w.items.len(), w.plan.0.len(), w.queue.items.len(), w.queue.raws.len()), (6, 6, 0, 0, 0), "one transaction for each, none twice");
    let ids: Vec<String> = w.items.iter().map(|b| encode(&book::entry_id(b))).collect();
    let mut anchored = chain.anchored();
    anchored.sort();
    let mut mine = ids.clone();
    mine.sort();
    assert_eq!(anchored, mine);
    assert_eq!(p.backup().1, 5, "five entries came after the backup");
    p.open("link");
    let states: Vec<Value> = ["accounts", "rows"].iter().flat_map(|k| p.page("link").member(k).and_then(Value::as_arr).cloned().unwrap_or_default()).filter_map(|r| r.member("state").cloned()).collect();
    assert_eq!(states.len(), 4);
    chain.passes(BLOCK_SECS * 2);
    p.now_ms += BLOCK_SECS * 2000;
    p.act("refresh", "{}");
    let states: Vec<Value> = ["accounts", "rows"].iter().flat_map(|k| p.page("link").member(k).and_then(Value::as_arr).cloned().unwrap_or_default()).filter_map(|r| r.member("state").cloned()).collect();
    assert_eq!((states, p.text("link", "home")), (vec![Value::Str("live".into()); 4], "Ethereum".to_string()));
}

fn linked() -> (Page, Ground, String) {
    let (mut p, chain, id) = made();
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"youtube","handle":"a channel"}"#);
    assert_eq!(p.state("link-account"), "link-send");
    send(&mut p);
    p.settle();
    assert_eq!(p.state("link-go"), "link-done", "{:?}", p.page("link-go"));
    p.now_ms += BLOCK_SECS * 3000;
    (p, chain, id)
}

#[test]
fn with_a_home_each_is_one_transaction_and_what_is_linked_already_is_passed_by() {
    let _one = fast();
    let (mut p, chain, id) = linked();
    let sent = chain.raws().len();
    assert_eq!(sent, 3);
    four(&mut p, &id);
    p.open("link-form");
    assert_eq!((bads(&p, "accounts"), bads(&p, "items")), (vec!["bound".to_string(), "-".into()], vec!["-".to_string(); 2]));
    p.act("face-write", "{}");
    assert_eq!(p.whose().plan.0.len(), 3, "victim: a creator who comes back to add one and is stopped by the one he has");
    send(&mut p);
    p.settle();
    assert_eq!((p.state("link-go").as_str(), chain.raws().len() - sent, hashes(&p)), ("link-done", 3, 3));
    p.now_ms += BLOCK_SECS * 3000;
    four(&mut p, &id);
    p.open("link-form");
    assert_eq!((bads(&p, "accounts"), bads(&p, "items")), (vec!["bound".to_string(); 2], vec!["bound".to_string(); 2]));
    p.act("face-write", "{}");
    assert_eq!((p.state("link-form").as_str(), p.int("link-done", "sent"), chain.raws().len()), ("link-done", Some(0), sent + 3), "all of them stand: nothing is left to do");
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"youtube","handle":"a channel"}"#);
    assert_eq!(p.state("link-account"), "link-account.bound");
}

#[test]
fn a_line_that_is_not_right_stops_all_of_them_and_is_named() {
    let _one = fast();
    let (mut p, _, id) = made();
    let mut forged = consent(&id, &SITE_KEY, "nedavah");
    let last = forged.len() - 40;
    forged.replace_range(last..last + 1, if &forged[last..last + 1] == "a" { "b" } else { "a" });
    let elsewhere = consent(&format!("0x{}", "11".repeat(20)), &SITE_KEY, "nedavah");
    for (accounts, consents, what) in [
        (vec!["YouTube:x", "web:a"], vec![], "FaceSayPlatformLabel"),
        (vec!["web:b", "web: a"], vec![], "FaceSayHandleEnds"),
        (vec!["web:caf\u{e9}"], vec![], "FaceSayHandleChar"),
        (vec!["web:"], vec![], "FaceSayHandleLength"),
        (vec!["web:a"], vec![elsewhere.clone()], "FaceSayConsentRoot"),
        (vec!["web:a"], vec![forged.clone()], "FaceSayConsentSigner"),
    ] {
        again(&mut p, &entry(&accounts, &consents));
        p.open("link-form");
        p.act("face-write", "{}");
        assert_eq!((p.state("link-form").as_str(), p.fault("link-form").as_str(), p.whose().plan.0.len()), ("link-form.from-site", what, 0), "victim: one whose good lines are sent beside one that is not his");
    }
    again(&mut p, &entry(&[], &[]));
    assert_eq!(p.state("unlock"), "link-form", "a request to link that names nothing is a request too");
    assert_eq!(p.open("link-form"), "link-form");
    let paste = |p: &mut Page, t: &str| {
        p.act("read-consent", &format!(r#"{{"text":"{t}"}}"#));
        p.state("link-form")
    };
    assert_eq!(paste(&mut p, "hello"), "link-form.not-consent");
    assert_eq!(paste(&mut p, &elsewhere), "link-form.other-root");
    assert_eq!(paste(&mut p, &forged), "link-form.bad-signer");
    let good = consent(&id, &SITE_KEY, "nedavah");
    assert_eq!(paste(&mut p, &good), "link-form.one");
    p.act("face-write", "{}");
    assert_eq!(p.state("link-form"), "link-send");
    p.open("link-form");
    assert_eq!(paste(&mut p, &good), "link-form.written");
    p.open("link-account");
    for (platform, handle, sub) in [("You", "x", "bad-platform"), ("web", "a\u{e9}", "bad-char"), ("web", "", "bad-length"), ("web", "a ", "bad-ends")] {
        p.act("FaceAccount", &format!(r#"{{"platform":"{platform}","handle":"{handle}"}}"#));
        assert_eq!(p.state("link-account"), format!("link-account.{sub}"));
    }
}

#[test]
fn without_a_backup_nothing_is_agreed_to_and_nothing_is_sent() {
    let _one = fast();
    let mut p = Page::fresh();
    p.made();
    let chain = p.on_chain();
    let id = p.text("zk", "identity");
    chain.fund(&id, ETH);
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"a"}"#);
    assert_eq!((p.state("link-account").as_str(), p.fault("link-account").as_str(), p.whose().plan.0.len()), ("link-account", "WNeedBackup", 0));
    assert_eq!(p.open("link-send"), "link-send", "the beginning of the ledger still waits");
    p.act("SendBatch", "{}");
    assert_eq!((p.state("link-send").as_str(), p.fault("link-send").as_str(), chain.raws().len()), ("link-send", "WNeedBackup", 0), "victim: one whose identity is public and lost with this browser");
}

#[test]
fn a_balance_too_small_sends_nothing_and_says_what_is_missing() {
    let _one = fast();
    let (mut p, chain, id) = made();
    chain.fund(&id, 1_000);
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"a"}"#);
    p.open("link-send");
    assert_eq!(fee(&p, "enough"), Value::Bool(false));
    p.act("SendBatch", "{}");
    assert_eq!((p.state("link-send").as_str(), chain.raws().len()), ("fund", 0), "victim: one whose first transactions go and whose link stays behind for want of money");
    assert_eq!(p.open("fund"), "fund");
    let wei = u128::from_str_radix(p.text("fund", "wei").trim_start_matches("0x"), 16).expect("wei");
    assert_eq!((p.text("fund", "address"), p.text("fund", "gap").ends_with(" ETH"), wei > 0), (id.clone(), true, true));
    p.act("ReadChain", "{}");
    assert_eq!(p.state("fund"), "fund.not-seen");
    p.act("fund-wallet", "{}");
    assert_eq!(p.state("fund"), "fund.asking");
    p.act("wallet-refused", r#"{"detail":"denied"}"#);
    assert_eq!((p.state("fund").as_str(), p.text("fund", "detail").as_str()), ("fund.refused", "denied"));
    chain.fund(&id, 1_000 + wei);
    p.act("fund-wallet", "{}");
    p.act("wallet-confirmed", &format!(r#"{{"hash":"0x{}"}}"#, "ab".repeat(32)));
    assert_eq!(p.state("fund"), "fund.arrived", "what is missing is just enough");
    send(&mut p);
    p.settle();
    assert_eq!((p.state("link-go").as_str(), chain.raws().len()), ("link-done", 3), "what was quoted covers all of them");
}

#[test]
fn a_page_closed_on_the_way_waits_on_and_signs_no_second_transaction() {
    let _one = fast();
    let (mut p, chain, _) = made();
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"a"}"#);
    chain.mines(false);
    send(&mut p);
    p.until(|p| p.whose().queue.items.iter().any(|q| q.step.in_flight()));
    let kept = p.kept.clone();
    p.until(|_| chain.raws().len() == 1);
    for (name, kept) in [("before it was sent", kept), ("after", p.kept.clone())] {
        chain.mines(false);
        let mut q = Page::on(kept);
        q.now_ms = p.now_ms;
        q.chain = Some(chain.clone());
        q.start("null", false);
        q.open("unlock");
        assert!(q.step("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#)));
        q.until(|q| q.state("unlock") == "home");
        assert!(q.step("Open", r#"{"screen":"link-send","args":{}}"#));
        assert_eq!(q.state("link-send"), "link-go", "{name}");
        assert_eq!((rows(&q, "link-go", "rows"), q.flag("flying")), (vec!["genesis - - run".to_string()], false));
        let first = chain.raws()[0].clone();
        chain.mines(true);
        q.settle();
        assert_eq!(q.state("link-go"), "link-send", "{name}: what is left is agreed to anew");
        assert!(chain.raws().iter().all(|r| *r == first), "victim: one who pays twice for one entry");
        assert!(q.whose().queue.items.is_empty());
    }
}

#[test]
fn a_transaction_the_nodes_forgot_goes_out_again_as_it_was() {
    let _one = fast();
    let (mut p, chain, _) = made();
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"a"}"#);
    chain.mines(false);
    send(&mut p);
    p.until(|_| chain.raws().len() == 1);
    chain.forgets_the_pool();
    p.until(|_| chain.raws().len() == 2);
    let raws = chain.raws();
    assert_eq!(raws[0], raws[1], "the same bytes, never another with its number");
    chain.mines(true);
    p.settle();
    assert_eq!(p.state("link-go"), "link-done");
}

#[test]
fn a_request_the_browser_sends_twice_is_one_transaction() {
    let _one = fast();
    let (mut p, chain, _) = made();
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"a"}"#);
    chain.bend(|a| (a.method == "eth_sendRawTransaction" && matches!(a.said, Say::Ok(_))).then(|| Say::Err(-32000, "already known".into())));
    send(&mut p);
    p.settle();
    assert_eq!((p.state("link-go").as_str(), chain.raws().len(), hashes(&p)), ("link-done", 3, 3), "victim: one whose browser repeats a request whose answer was cut, and is told it failed");
}

#[test]
fn a_refusal_a_revert_and_nodes_that_fall_silent_are_told_apart_and_can_be_tried_again() {
    let _one = fast();
    let (mut p, chain, _) = made();
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"a"}"#);
    chain.bend(|a| (a.method == "eth_sendRawTransaction").then(|| Say::Err(-32000, "transaction underpriced".into())));
    send(&mut p);
    p.settle();
    assert_eq!((p.state("link-go").as_str(), rows(&p, "link-go", "rows")[0].as_str(), p.text("link-go", "detail").as_str(), p.flag("flying")), ("link-go.refused", "genesis - - fail", "a.example: transaction underpriced", false));
    chain.straight();
    chain.forgets_the_pool();
    chain.reverts(true);
    p.act("SendBatch", "{}");
    assert_eq!((p.state("link-go").as_str(), rows(&p, "link-go", "rows")[0].as_str()), ("link-go.reverted", "genesis - - fail"));
    assert_eq!(p.whose().queue.items[0].step.as_str(), "reverted");
    chain.reverts(false);
    chain.mines(false);
    assert!(p.step("SendBatch", "{}"));
    let sent = chain.raws().len();
    p.until(|_| chain.raws().len() == sent + 1);
    chain.bend(|_| Some(Say::Cut));
    p.settle();
    assert_eq!(p.state("link-go"), "link-go.no-node");
    assert!(p.whose().queue.items[0].step.in_flight(), "victim: one whose transaction lands while the page says it was refused");
    chain.straight();
    chain.mines(true);
    p.act("refresh", "{}");
    assert_eq!(p.state("link-go"), "link-done", "{:?}", p.page("link-go"));
}

#[test]
fn a_home_that_is_long_in_coming_is_said_so_and_waited_for_on() {
    let _one = fast();
    let (mut p, chain, _) = made();
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"a"}"#);
    chain.bend(|a| (a.method == "eth_getLogs").then(|| Say::Ok("[]".into())));
    send(&mut p);
    p.settle();
    assert_eq!((p.state("link-go").as_str(), p.whose().items.len()), ("link-go.read-late", 2), "{:?}", p.page("link-go"));
    assert!(p.int("link-go", "readTo").is_some());
    chain.straight();
    p.act("refresh", "{}");
    assert_eq!((p.state("link-go").as_str(), p.whose().items.len()), ("link-done", 3));
}

#[test]
fn a_page_reopened_before_its_home_is_read_back_waits_for_it_and_writes_no_second_one() {
    let _one = fast();
    let (mut p, chain, _) = made();
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"a"}"#);
    chain.bend(|a| (a.method == "eth_getLogs").then(|| Say::Ok("[]".into())));
    send(&mut p);
    p.settle();
    assert_eq!(p.state("link-go"), "link-go.read-late");
    again(&mut p, "null");
    p.open("link-send");
    assert_eq!(rows(&p, "link-send", "txs"), ["account - a wait"]);
    send(&mut p);
    p.until(|p| p.int("link-go", "total") == Some(2));
    assert_eq!(rows(&p, "link-go", "rows")[0], "home - - run");
    chain.straight();
    p.settle();
    assert_eq!((p.state("link-go").as_str(), chain.raws().len(), p.whose().items.len(), hashes(&p)), ("link-done", 3, 3, 1), "victim: one who opens a second home because the first was slow to be read");
}

#[test]
fn a_key_handed_on_elsewhere_signs_nothing_more_here() {
    let _one = fast();
    let (mut p, chain, _) = linked();
    let sent = chain.raws().len();
    chain.hands_over(&author_key(&mut p), &PAY_KEY);
    chain.passes(BLOCK_SECS * 3);
    p.now_ms += BLOCK_SECS * 4000;
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"b"}"#);
    assert_eq!((p.open("link-send").as_str(), p.fault("link-send").as_str(), chain.raws().len()), ("link-send.no-estimate", "FaultWhatFaceRotating", sent + 1), "victim: one whose old key goes on writing what no longer counts");
}

#[test]
fn after_a_change_of_key_the_new_one_links_and_the_old_links_stand() {
    use zikaron_vault::backup::{self, FileOf, KeyOf, Whose};
    use zikaron_vault::envelope::{logical_rel, Doc};
    use zikaron_vault::identities::{Book, Office};
    use zikaron_vault::places::{key_slot_for, ACCOUNT};
    let _one = fast();
    let (mut p, chain, id) = linked();
    let (old, next) = (author_key(&mut p), PAY_KEY);
    let now = address_of_privkey(&next).expect("a key");
    let items = p.whose().items;
    let (seq, prev) = book::tip(&id, &items).expect("a tip");
    let body = Value::Obj(vec![("effective".into(), Value::Int(0)), ("kind".into(), Value::Str("handover".into())), ("statement_md".into(), Value::Str(String::new())), ("to".into(), Value::Str(encode(&now)))]);
    let hand = sealed(&old, "succession", seq, &prev, body);
    let bytes = p.backed_up();
    let (created, plain) = backup::open(&bytes, PASSWORD).expect("opens");
    let mut package = backup::package_of(&plain, |_| None).expect("a package");
    let mut reg = Book::parse(&package.registry).expect("a register");
    reg.lines[0].author_office = Some(Office { generation: 1, current: now, next: None, former: Vec::new() });
    package.registry = reg.to_bytes();
    package.keys.push(KeyOf { id: id.clone(), kind: "key".into(), account: key_slot_for(ACCOUNT, &encode(&now)), bytes: next.to_vec() });
    let rel = logical_rel(Doc::Entry, "", &hand).expect("a name");
    package.files.push(FileOf { whose: Whose::Seat { id: id.clone(), seat: zikaron_vault::roles::Role::Author }, rel, doc: Doc::Entry, bytes: hand.clone() });
    let bytes = backup::seal(&backup::package_bytes(&package), PASSWORD, created, zikaron_vault::keybox::params(), &[1; 24], &[2; 32]).expect("sealed");
    chain.anchors(&old, &hand, false);
    chain.hands_over(&old, &next);
    chain.fund(&encode(&now), ETH);
    chain.passes(BLOCK_SECS * 3);
    zikaron_vault::keybox::lock();
    let mut q = Page::fresh();
    q.chain = Some(chain.clone());
    q.now_ms = p.now_ms + 1_000_000;
    q.open("import-file");
    q.pick("pick-backup", "a.zikaron", bytes);
    q.act("PeekBackup", &format!(r#"{{"password":"{PASSWORD}"}}"#));
    assert_eq!(q.state("import-file"), "import-file.opened");
    q.open("import-pin");
    q.pin("import-pin", PIN);
    assert_eq!(q.open("import-check"), "import-check.ok", "{:?}", q.page("import-check"));
    q.open("link-account");
    q.act("FaceAccount", r#"{"platform":"web","handle":"b"}"#);
    let sent = chain.raws().len();
    send(&mut q);
    q.settle();
    assert_eq!((q.state("link-go").as_str(), chain.raws().len()), ("link-done", sent + 1), "{:?}", q.page("link-go"));
    let from = zikaron_webread::send::Unsigned::of_raw(chain.raws().last().expect("one")).expect("a transaction").1;
    assert_eq!(from, now, "victim: one whose links are signed by a key that is out of office");
    q.now_ms += BLOCK_SECS * 4000;
    q.open("link");
    let live = q.page("link").member("accounts").and_then(Value::as_arr).cloned().unwrap_or_default().iter().filter(|r| r.member("state").and_then(Value::as_str) == Some("live")).count();
    assert_eq!(live, 2, "{:?}", q.page("link"));
}

fn sealed(key: &[u8; 32], entry_type: &str, seq: u64, prev: &str, body: Value) -> Vec<u8> {
    let author = encode(&address_of_privkey(key).expect("a key"));
    let made = book::seal::<()>(book::Law::Two, &author, entry_type, seq, Some(prev), body, |pre, d| {
        let (_, digest) = zikaron::entry::presig_and_digest(pre, d);
        let (r, s, v) = zikaron::cryptox::sign_digest(key, &digest).ok_or(())?;
        Ok(encode(&[&r[..], &s[..], &[v]].concat()))
    });
    match made {
        book::Sealed::Done(e) => e.bytes,
        _ => panic!("sealed"),
    }
}

#[test]
fn the_logs_once_settled_are_kept_sealed_and_only_the_newer_blocks_are_asked_again() {
    let _one = fast();
    let (mut p, chain, id) = linked();
    chain.passes(BLOCK_SECS * 200);
    p.now_ms += BLOCK_SECS * 200_000;
    p.open("import-check");
    let kept = p.kept.get(zikaron_web::keep::KEY).expect("kept").clone();
    assert!(!String::from_utf8_lossy(&kept).contains(&id[2..]), "victim: one whose address a borrowed browser shows while locked");
    again(&mut p, "null");
    p.asked.clear();
    p.open("import-check");
    assert_eq!(p.state("import-check"), "import-check.ok");
    let deployed = format!("0x{:x}", zikaron_web::deploy::ROWS[0].from_block);
    let ranges: Vec<&String> = p.asked.iter().filter(|a| a.contains("eth_getLogs") && a.contains("0x36ea8a857a5fe813429d4d9947000c644a88809a")).collect();
    assert!(!ranges.is_empty() && ranges.iter().all(|a| !a.contains(&deployed)), "{ranges:?}");
    p.kept.insert(zikaron_web::keep::KEY.into(), b"damaged".to_vec());
    again(&mut p, "null");
    assert_eq!(p.open("import-check"), "import-check.ok", "a loss of it hurts nobody");
}

fn author_key(p: &mut Page) -> [u8; 32] {
    p.open("backup-words");
    p.act("RevealWords", &format!(r#"{{"pin":"{PIN}"}}"#));
    let e = zikaron_vault::words::entropy_of(&p.words("backup-words").join(" ")).expect("words");
    zikaron_vault::words::derive(&e, &zikaron_vault::family::path(zikaron_vault::roles::Role::Author)).expect("a key")
}

#[test]
fn records_another_machine_wrote_stop_the_sending() {
    let _one = fast();
    let (mut p, chain, _) = made();
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"a"}"#);
    p.open("link-send");
    let key = author_key(&mut p);
    let who = p.whose();
    let body = zikaron_ledger::face::Writer::of(&who.items).expect("a root").home(1).expect("a body");
    let (seq, prev) = book::tip(&book::root_of(&who.items).expect("a root"), &who.items).expect("a tip");
    chain.anchors(&key, &sealed(&key, "zikaron.face/1", seq, &prev, body), true);
    let sent = chain.raws().len();
    p.now_ms += BLOCK_SECS * 2000;
    send(&mut p);
    p.settle();
    assert_eq!((p.state("link-go").as_str(), chain.raws().len()), ("import-check", sent), "victim: one whose ledger forks because two machines wrote");
    assert!(!p.flag("checked"));
    assert_eq!(p.open("import-check"), "import-check.behind");
}

#[test]
fn a_contract_that_is_not_the_one_pinned_is_sent_nothing() {
    let _one = fast();
    let (mut p, chain, _) = made();
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"a"}"#);
    chain.code_of(zikaron_web::deploy::ROWS[0].registry, Some(&[0x60, 0x00]));
    send(&mut p);
    p.settle();
    assert_eq!((p.state("link-go").as_str(), p.fault("link-go").as_str(), chain.raws().len()), ("link-go.refused", "FaultWhatRegistryCode", 0));
}

#[test]
fn a_price_that_rose_past_what_was_agreed_to_is_asked_about_again() {
    let _one = fast();
    let (mut p, chain, _) = made();
    p.open("link-account");
    p.act("FaceAccount", r#"{"platform":"web","handle":"a"}"#);
    p.open("link-send");
    let cap = fee(&p, "cap");
    chain.base_fee(40_000_000_000);
    chain.passes(BLOCK_SECS);
    assert!(p.step("SendBatch", "{}"));
    p.settle();
    assert_eq!((p.state("link-go").as_str(), chain.raws().len()), ("link-send", 0), "victim: one who agreed to one sum and pays another");
    p.open("link-send");
    assert_ne!(fee(&p, "cap"), cap);
}

#[test]
fn what_the_browser_did_not_store_is_not_sent() {
    let _one = fast();
    let (mut p, chain, _) = made();
    p.open("link-account");
    p.stores = false;
    p.act("FaceAccount", r#"{"platform":"web","handle":"a"}"#);
    assert_eq!((p.state("link-account").as_str(), p.fault("link-account").as_str()), ("link-account", "WNotStored"));
    p.stores = true;
    p.act("FaceAccount", r#"{"platform":"web","handle":"a"}"#);
    p.stores = false;
    send(&mut p);
    p.settle();
    assert_eq!((p.state("link-go").as_str(), p.fault("link-go").as_str(), chain.raws().len()), ("link-go.refused", "WNotStored", 0), "victim: one who pays for a transaction no reload knows of");
    p.stores = true;
    p.act("SendBatch", "{}");
    assert_eq!(p.state("link-go"), "link-done");
}
