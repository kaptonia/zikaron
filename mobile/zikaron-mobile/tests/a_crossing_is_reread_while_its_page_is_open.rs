mod common;

use app::bridge::{Flow, Row, Shown};
use common::*;

#[test]
fn a_deposit_on_its_way_wakes_its_page_within_half_a_minute() {
    let r = root("crossing");
    let mut h = hand_with_a_ledger(&r);
    let n = node();
    point(&mut h, &[&n]);
    look(&mut h, "settings", "{}");
    quiet(&mut h);
    let step = zikaron_ethbridge::table::FlowStep { step: zikaron_ethbridge::table::STEP_DEPOSIT.into(), chain: CHAIN, state: "sent".into(), tx: format!("0x{}", "0c".repeat(32)) };
    let flow = Flow { id: "f".into(), from: CHAIN, to: 10, amount: "100000000000000000".into(), steps: vec![step], began: 1_790_000_000, ..Default::default() };
    h.shell.bridge = Some(Shown {
        home: h.shell.home.as_ref().expect("a home").root().to_path_buf(),
        chains: h.shell.settings.chains.iter().map(|c| c.chain_id).collect(),
        rows: Ok(vec![Row { flow, state: zikaron_ethbridge::judge::State::Sent, unread: None }]),
        arrived: Vec::new(),
        reverted: Vec::new(),
        gates: Vec::new(),
        at: now_ms() / 1000,
    });
    let row = member(&look(&mut h, "settings", "{}"), "more.network.chains.0.moves.0").clone();
    assert!(said(&row, "amount").starts_with("0.1") && said(&row, "tx").starts_with("0x0c"), "{row:?}");
    let wake = h.turn(now_ms()).wake_ms.expect("a time to look again");
    assert!((1..=30_000).contains(&wake), "victim: one who watches a deposit that has long arrived: {wake}");
    for (from, title, label, sum) in [(1, "Deposit ETH", "Amount (ETH)", "0.25 ETH"), (777_777, "Deposit", "Amount", "0.25")] {
        let form = member(&look(&mut h, "settings", &format!(r#"{{"bridge":{{"from":{from},"to":10,"amount":"0.25"}}}}"#)), "more.bridge").clone();
        assert_eq!((said(&form, "title"), said(&form, "label"), said(&form, "sum")), (title, label, sum), "victim: one asked for a coin the chain does not use: {form:?}");
    }
    for (from, to, route) in [(1, 8453, "Base official bridge"), (11_155_111, 84_532, "Base Sepolia testnet official bridge")] {
        let form = member(&look(&mut h, "settings", &format!(r#"{{"bridge":{{"from":{from},"to":{to},"amount":""}}}}"#)), "more.bridge").clone();
        assert_eq!((said(&form, "route"), said(&form, "arrive")), (route, "Usually within 30 minutes"), "victim: one told a deposit to Base has no time to arrive in: {form:?}");
    }
    let _ = std::fs::remove_dir_all(&r);
}
