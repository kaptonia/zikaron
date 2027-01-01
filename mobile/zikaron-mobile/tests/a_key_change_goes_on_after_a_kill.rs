mod common;

use app::roles::Role;
use common::*;

const HER: &str = "0x2da333b436f845d65c9a9d7bea9a819062e3c2ff";

fn seat(h: &app::handset::Hand, role: Role) -> (String, u64, Option<String>) {
    let reg = h.shell.identities.as_ref().expect("identities");
    let (row, _) = reg.now().expect("one in use");
    let o = row.office(role).expect("a key in office");
    (app::key::Address(o.current).hex(), o.generation, o.next.map(|n| app::key::Address(n).hex()))
}

fn held(address: &str) -> bool {
    let a = app::key::Address::parse(address).expect("an address");
    app::key::load(Some(&app::places::key_slot(&a))).ok().flatten().is_some()
}

fn began(h: &mut app::handset::Hand, words: bool) {
    look(h, "settings", "{}");
    quiet(h);
    let mut r = turning(h, r#","newWords":true"#);
    for _ in 0..12 {
        if said(&r, "stage") == "ready" {
            break;
        }
        assert!(stepped(h, &r), "{r:?}");
        if said(&r, "stage") != "ready" {
            look(h, "settings", "{}");
            quiet(h);
        }
        r = turning(h, r#","newWords":true"#);
    }
    assert_eq!(said(&r, "stage"), "ready", "{r:?}");
    let a = if words && !on(&r, "half") {
        assert!(on(member(&r, "newWords"), "may"), "{r:?}");
        assert!(ok(&ask(h, r#"{"do":"NewIdentity"}"#)));
        let (all, picks) = (h.shown_words(), h.shell.new_words.as_ref().expect("new words").picks);
        let answers: Vec<String> = picks.iter().map(|i| format!(r#"[{i},"{}"]"#, all[*i])).collect();
        ask(h, &format!(r#"{{"do":"Rotate","step":"begin","source":"new-words","answers":[{}]}}"#, answers.join(",")))
    } else {
        ask(h, &format!(r#"{{"do":"Rotate","step":"begin","source":"{}"}}"#, if words { "new-words" } else { "same-words" }))
    };
    assert!(ok(&a), "{a:?}");
    quiet(h);
}

fn verdict_of(h: &mut app::handset::Hand, code: &str, endpoints: &str) -> zikaron::json::Value {
    let a = ask(h, &format!(r#"{{"do":"CheckPayload","code":"{code}","endpoints":"{endpoints}","registry":"","fromBlock":"","now":"","file":"","terms":""}}"#));
    assert!(ok(&a), "victim: one whose check is refused before it starts, for the very nodes the page shows: {a:?}");
    quiet(h);
    let more = member(&look(h, "verify", "{}"), "more").clone();
    assert_eq!(h.leave_result("grant"), Ok(true));
    more
}

fn walked(mut h: app::handset::Hand, r: &std::path::Path, role: Role) -> (app::handset::Hand, Vec<String>) {
    let was = seat(&h, role);
    let mut seen: Vec<String> = Vec::new();
    for _ in 0..24 {
        h = again(h, r);
        let told = alerts(&mut h);
        let at = turning(&mut h, "");
        let stage = said(&at, "stage").to_string();
        let (now, _, next) = seat(&h, role);
        assert!(held(&now), "victim: one whose ledger no key can write any more, killed at {stage}");
        assert!(next.iter().all(|n| held(n)), "victim: one whose next key is gone after it was declared, killed at {stage}");
        assert!(now != was.0 || seen.iter().all(|x| x != "accede"), "{stage}: {seen:?}");
        let made = next.is_some();
        let halfway = made || ["declare", "write", "anchoring", "accede", "sweep"].contains(&stage.as_str());
        assert_eq!(told.iter().any(|a| said(a, "kind") == "turning" && said(a, "go") == "rotate"), halfway, "victim: one whose app was killed halfway and who is told nothing is left to do, at {stage}: {told:?}");
        assert_eq!(!said(&at, "under").is_empty(), halfway, "the entry says where it stands, at {stage}: {at:?}");
        if ["ready", "done"].contains(&stage.as_str()) {
            break;
        }
        assert!(member(&at, "steps").as_arr().is_some_and(|x| x.len() == 4) || ["behind", "owed"].contains(&stage.as_str()), "{at:?}");
        if seen.last() != Some(&stage) {
            seen.push(stage.clone());
        }
        assert!(stepped(&mut h, &at), "{at:?}");
    }
    let now = seat(&h, role);
    assert_eq!(now.1, was.1 + 1, "{seen:?}");
    assert_ne!(now.0, was.0);
    assert!(ok(&ask(&mut h, r#"{"do":"Annotate","subject":"","note":"written by the new key"}"#)), "{seen:?}");
    quiet(&mut h);
    all_sent(&mut h);
    (h, seen)
}

#[test]
fn a_key_change_killed_at_every_step_is_taken_up_where_it_stood() {
    let r = root("turning");
    hurried();
    let v = venue();
    let mut h = hand_with_a_ledger(&r);
    in_venue(&mut h, &v);
    let root = seat(&h, Role::Author).0;
    let bytes = photo(5, 3_000);
    wrote(&mut h, "tide.jpg", &bytes);
    let grant = granted(&mut h, &Granting { grantee: HER, work: &sha(&bytes), terms: &sha(b"terms"), window: None });
    all_sent(&mut h);
    let code = said(&ask(&mut h, &format!(r#"{{"do":"CopyGrantCode","grant":"{grant}"}}"#)), "answer.code").to_string();
    began(&mut h, false);
    let (mut h, seen) = walked(h, &r, Role::Author);
    for step in ["declare", "write", "anchoring", "accede"] {
        assert!(seen.iter().any(|x| x == step), "{step} was passed: {seen:?}");
    }
    assert_eq!(v.in_office(&root), seat(&h, Role::Author).0);
    let shown = look(&mut h, "vault", "{}").member("identities").and_then(zikaron::json::Value::as_arr).cloned().expect("identities");
    assert_eq!(said(&shown[0], "authorRoot"), root, "victim: one who grants to a key that will be changed again");
    assert_eq!(said(&shown[0], "author"), seat(&h, Role::Author).0);

    let node = said(&look(&mut h, "verify", "{}"), "more.nodes.0").to_string();
    assert!(node.starts_with("http://"), "one node, shown as its address: {node}");
    for endpoints in [String::new(), node.clone(), format!("{CHAIN}={node}")] {
        let more = verdict_of(&mut h, &code, &endpoints);
        assert!(member(&more, "grantFailed") == &zikaron::json::Value::Null && member(&more, "grantStage") == &zikaron::json::Value::Null, "{more:?}");
        assert_eq!(said(&more, "grant.issuer"), root, "signed by the key before the change");
        assert!(["ok", "unread", "open"].contains(&said(&more, "grant.head.kind")), "victim: one who waits for ever on a grant from a key since changed: {more:?}");
    }

    began(&mut h, true);
    let (mut h, _) = walked(h, &r, Role::Author);
    let at = turning(&mut h, "");
    assert_eq!(v.in_office(&root), seat(&h, Role::Author).0);
    assert!(!on(&at, "half") && said(&at, "wordsNote").is_empty(), "the other side has no ledger and follows by itself: {at:?}");
    let _ = std::fs::remove_dir_all(&r);
}
