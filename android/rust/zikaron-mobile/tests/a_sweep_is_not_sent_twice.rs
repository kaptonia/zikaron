mod common;

use common::*;

#[test]
fn a_balance_on_its_way_to_the_new_key_is_waited_for_and_not_sent_again() {
    let r = root("sweep");
    hurried();
    let v = venue();
    let mut h = hand_with_a_ledger(&r);
    in_venue(&mut h, &v);
    all_sent(&mut h);
    turning(&mut h, "");
    assert!(ok(&ask(&mut h, r#"{"do":"Rotate","step":"begin","source":"same-words"}"#)));
    quiet(&mut h);
    let mut at = turning(&mut h, "");
    while ["declare", "write"].contains(&said(&at, "stage")) {
        assert!(stepped(&mut h, &at));
        at = turning(&mut h, "");
    }
    assert_eq!(said(&at, "stage"), "sweep", "{at:?}");
    let (chain, value) = (member(&at, "chainId").as_int().expect("a chain"), said(&at, "sweep.value").to_string());
    let press = |h: &mut app::handset::Hand| ask(h, &format!(r#"{{"do":"Rotate","step":"sweep","chain":{chain},"value":"{value}"}}"#));
    v.silent(true);
    let before = v.sent().len();
    let a = press(&mut h);
    assert!(ok(&a), "{a:?}");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while v.sent().len() == before && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(v.sent().len(), before + 1, "it left the phone");
    let on_its_way = look(&mut h, "send", "{}");
    assert_eq!((member(&on_its_way, "rotation.sending").as_int(), member(&on_its_way, "rotation.steps.2.lamp.busy")), (Some(chain), &zikaron::json::Value::Bool(true)), "{on_its_way:?}");
    h = again(h, &r);
    let at = turning(&mut h, "");
    assert_eq!((said(&at, "stage"), said(&at, "sweep.value")), ("sweep", value.as_str()), "the balance still stands on the old key");
    let asked = |v: &Venue| v.node.asked.lock().unwrap().iter().filter(|x| x.contains("eth_getTransactionReceipt")).count();
    let waits = asked(&v);
    assert!(ok(&press(&mut h)));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while asked(&v) == waits && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    v.silent(false);
    quiet(&mut h);
    let all: std::collections::BTreeSet<String> = v.sent()[before..].iter().cloned().collect();
    assert_eq!(all.len(), 1, "victim: one whose balance leaves twice, or whose second transfer eats what the first left for gas");
    let at = turning(&mut h, "");
    assert!(said(&at, "steps.2.said").contains("sent to the new key"), "{at:?}");
    let _ = std::fs::remove_dir_all(&r);
}
