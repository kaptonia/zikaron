mod common;

use common::*;

fn failed(h: &mut app::handset::Hand) -> String {
    look(h, "home", r#"{"card":"send"}"#);
    quiet(h);
    let sheet = look(h, "send", "{}");
    assert!(!on(member(&sheet, "shown"), "estimating"), "nothing is being read");
    format!("{:?}", member(&sheet, "estimateFailed"))
}

#[test]
fn an_estimate_refused_before_it_is_asked_says_why_until_one_can_be_made() {
    let r = root("estimate");
    let mut h = hand_with_a_ledger(&r);
    let id = rows(&mut h)[0].id.clone();
    ask(&mut h, &format!(r#"{{"do":"QueueEntry","id":"{id}"}}"#));
    quiet(&mut h);
    assert!(h.shell.settings.chain_id().is_none() && h.shell.sendable_now() == 1, "one entry waits and no chain is set");
    let why = failed(&mut h);
    assert!(why.contains("NO_CHAIN_ID"), "victim: one left reading \"Estimating\" for good with no chain set: {why}");
    let n = node();
    point(&mut h, &[&n]);
    look(&mut h, "home", "{}");
    quiet(&mut h);
    let why = failed(&mut h);
    assert!(!why.contains("NO_CHAIN_ID"), "a chain is set, and the old refusal is gone: {why}");
    let _ = std::fs::remove_dir_all(&r);
}
