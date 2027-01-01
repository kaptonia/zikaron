use crate::reads::chain_id;
use crate::world::{both, err, ok, quoted, Ask, Both, Say, World};
use std::time::Duration;
use zikaron::hexfmt::encode;
use zikaron::json::Value;
use zikaron_webread::nonce::Own;
use zikaron_webread::send::{Fees, Unsigned};
use zikaron_webread::Question;

const WHO: [u8; 20] = [0x22; 20];

fn counts(says: Vec<[Say; 2]>, held: fn(&Ask) -> Say) -> World {
    World::new(1, says.len(), move |a| {
        let at = a.params.as_arr().and_then(|p| p.get(1)).and_then(Value::as_str);
        match (a.method, at) {
            ("eth_chainId", _) => chain_id(a, 1),
            ("eth_getTransactionCount", Some("latest")) => (20 + 60 * a.node as u64, says[a.node][0].clone()),
            ("eth_getTransactionCount", _) => (40 + 60 * a.node as u64, says[a.node][1].clone()),
            _ => (15, held(a)),
        }
    })
}

fn n(latest: u64, pending: u64) -> [Say; 2] {
    [quoted(&format!("0x{latest:x}")), quoted(&format!("0x{pending:x}"))]
}

fn own(nonce: u64) -> Own {
    Own { chain: Some(1), from: Some(WHO), nonce, tx: [nonce as u8; 32] }
}

#[test]
fn the_next_number_is_the_second_highest_told_or_the_highest_mined_past_ones_own() {
    let none = |_: &Ask| ok("null");
    let holding = |a: &Ask| if a.node == 0 { ok(&format!(r#"{{"from":"{}","nonce":"0x5"}}"#, encode(&WHO))) } else { ok("null") };
    let q = |own: Vec<Own>| Question::Nonce { from: WHO, own };
    for (says, own, held, want) in [
        (vec![n(5, 6), n(5, 5)], vec![], none as fn(&Ask) -> Say, "Nonce(5)"),
        (vec![n(5, 6), n(5, 6)], vec![], none, "Nonce(6)"),
        (vec![n(5, 9), n(5, 7), n(5, 5)], vec![], none, "Nonce(7)"),
        (vec![n(6, 6), n(5, 5)], vec![], none, "Nonce(6)"),
        (vec![n(5, 8)], vec![], none, "Nonce(8)"),
        (vec![n(5, 6), n(5, 5)], vec![own(5)], holding, "Nonce(6)"),
        (vec![n(5, 5), n(5, 5)], vec![own(5)], none, "Nonce(5)"),
        (vec![n(5, 6), [Say::Late, Say::Late]], vec![], none, "Nonce(6)"),
        (vec![[Say::Http(500), Say::Http(500)], [Say::Late, Say::Late]], vec![], none, "NODE_REFUSED"),
        (vec![[quoted("0xzz"), quoted("0xzz")]], vec![], none, "CHAIN_SHAPE"),
    ] {
        let b = both(&counts(says.clone(), held), &[q(own)]);
        assert!(b.said[0].starts_with(want), "{says:?}: {}", b.said[0]);
    }
}

#[test]
fn a_gap_before_a_number_is_told_only_when_every_node_said_all() {
    let q = |nonce: u64| Question::Gap { from: WHO, own: vec![own(5)], nonce };
    for (says, nonce, want) in [(vec![n(5, 5), n(5, 5)], 7, "Gap(Some(Gap { next: 5, nonce: 7 }))"), (vec![n(5, 5), n(7, 7)], 7, "Gap(None)"), (vec![n(5, 5), [Say::Late, Say::Late]], 7, "Gap(None)"), (vec![n(5, 5), n(5, 5)], 5, "Gap(None)")] {
        let b = both(&counts(says, |_| ok("null")), &[q(nonce)]);
        assert_eq!(b.said[0], want);
    }
}

fn estimating(says: Vec<Say>) -> World {
    World::new(1, says.len(), move |a| match a.method {
        "eth_chainId" => chain_id(a, 1),
        "eth_blockNumber" => (40 * (a.node as u64 + 1), quoted("0x40")),
        _ => (40 * (a.node as u64 + 1), says[a.node].clone()),
    })
}

fn a_call() -> Value {
    zikaron_webread::send::estimate_call(&WHO, &[9; 20], &[1, 2])
}

#[test]
fn gas_is_the_larger_of_the_first_two_told_at_one_block() {
    for (says, want) in [
        (vec![quoted("0x5208"), quoted("0x6000"), quoted("0x9000")], "Gas(24576)"),
        (vec![quoted("0x5208"), Say::Late], "Gas(21000)"),
        (vec![err(3, "execution reverted: no"), err(3, "execution reverted: no")], "GAS_REFUSED"),
        (vec![err(-32000, "insufficient funds for gas"), Say::Late], "GAS_REFUSED"),
        (vec![Say::Late, Say::Late], "NODE_TIMEOUT"),
        (vec![quoted("0xffffffffffffffff"), quoted("0x1")], "GAS_REFUSED"),
        (vec![ok("7"), ok("7")], "CHAIN_SHAPE"),
    ] {
        let b = both(&estimating(says.clone()), &[Question::Gas { call: a_call(), every: false }]);
        assert!(b.said[0].starts_with(want), "{says:?}: {}", b.said[0]);
        assert!(b.ours.iter().filter(|(_, m, _)| m == "eth_estimateGas").all(|(_, _, p)| p.ends_with(r#","0x40"]"#)));
    }
}

#[test]
fn the_charge_for_data_is_none_where_no_contract_tells_it() {
    let tx = Fees::of(Some(10), Some(3)).draft(10, [9; 20], 5, &[1, 2, 3]).payload();
    let world = |code: &'static str, fee: Say| World::new(10, 2, move |a| match a.method {
        "eth_chainId" => chain_id(a, 10),
        "eth_getCode" => (30 * (a.node as u64 + 1), quoted(code)),
        _ => (30 * (a.node as u64 + 1), fee.clone()),
    });
    let word = quoted(&format!("0x{:064x}", 7_000));
    for (code, fee, want) in [("0x", ok("null"), "DataFee(0)"), ("0x60", word.clone(), "DataFee(7000)"), ("0x60", quoted("0x01"), "CHAIN_SHAPE"), ("zz", word, "CHAIN_SHAPE")] {
        let b = both(&world(code, fee), &[Question::DataFee(tx.clone())]);
        assert!(b.said[0].starts_with(want), "{want}: {}", b.said[0]);
    }
}

fn signed() -> Vec<u8> {
    let fees = zikaron_anchor::send::Fees::of(Some(10), Some(3));
    zikaron_anchor::send::sign_plain(&[7; 32], 1, [9; 20], 5, &[1], fees, 3).expect("signed").0
}

fn hash() -> [u8; 32] {
    zikaron::cryptox::keccak256(&signed())
}

fn sent(says: Vec<Say>, known: bool) -> Both {
    let w = World::new(1, says.len(), move |a| match a.method {
        "eth_chainId" => chain_id(a, 1),
        "eth_sendRawTransaction" => (10, says[a.node].clone()),
        _ => (20 * (a.node as u64 + 1), if known { ok(r#"{"hash":"0x01"}"#) } else { ok("null") }),
    });
    both(&w, &[Question::Send { raw: signed(), every: false }])
}

#[test]
fn a_broadcast_ends_at_the_first_node_that_takes_it() {
    let echo = || quoted(&encode(&hash()));
    for (says, known, want, asked) in [
        (vec![echo(), echo()], false, "sent", 1),
        (vec![Say::Late, echo()], false, "sent", 2),
        (vec![Say::Http(429), Say::Http(503), echo()], false, "sent", 3),
        (vec![quoted("0x01"), echo()], false, "sent", 2),
        (vec![quoted("0x01"), quoted("0x01")], false, "UNREACHABLE", 2),
        (vec![err(-32000, "already known"), echo()], true, "sent", 1),
        (vec![err(-32000, "nonce too low"), echo()], false, "NONCE_USED", 1),
        (vec![err(-32000, "insufficient funds"), echo()], false, "INSUFFICIENT_FUNDS", 1),
        (vec![Say::Late, Say::Late], true, "sent", 2),
        (vec![Say::Late, Say::Cut("reset")], false, "UNREACHABLE", 2),
    ] {
        let b = sent(says.clone(), known);
        assert!(b.said[0].starts_with(want), "{says:?}: {}", b.said[0]);
        assert_eq!(b.ours.iter().filter(|(_, m, _)| m == "eth_sendRawTransaction").count(), asked, "{says:?}");
    }
}

fn receipt(block: u64, status: u64) -> Say {
    ok(&format!(r#"{{"blockHash":"0x{block:064x}","blockNumber":"0x{block:x}","status":"0x{status:x}"}}"#))
}

fn waiting(says: Vec<Vec<Say>>, wait: u64) -> Both {
    let w = World::new(1, says.len(), move |a| match a.method {
        "eth_chainId" => (20 * (a.node as u64 + 1), quoted("0x1")),
        _ => (25 * (a.node as u64 + 1), says[a.node].get(a.nth).or(says[a.node].last()).unwrap().clone()),
    });
    both(&w, &[Question::Receipt { tx: [0xab; 32], wait: Duration::from_millis(wait), beats: vec![Duration::from_millis(200)] }])
}

#[test]
fn a_receipt_counts_from_two_or_from_one_no_other_gainsays() {
    let null = || ok("null");
    for (says, wait, want) in [
        (vec![vec![receipt(0x11, 1)], vec![receipt(0x11, 1)]], 3_000, "Included { status: 1, block_number: 17 }"),
        (vec![vec![receipt(0x11, 0)], vec![receipt(0x11, 0)]], 3_000, "Included { status: 0, block_number: 17 }"),
        (vec![vec![receipt(0x11, 0)], vec![Say::Http(500)]], 3_000, "Included { status: 0, block_number: 17 }"),
        (vec![vec![receipt(0x11, 1)], vec![null()]], 500, "Split"),
        (vec![vec![receipt(0x11, 1)], vec![null(), receipt(0x11, 1)]], 3_000, "Included { status: 1, block_number: 17 }"),
        (vec![vec![receipt(0x11, 1)], vec![receipt(0x12, 1)]], 500, "NotYet"),
        (vec![vec![receipt(0x11, 1)], vec![receipt(0x12, 1)], vec![receipt(0x12, 1)]], 500, "Included { status: 1, block_number: 18 }"),
        (vec![vec![null()], vec![null()]], 500, "NotYet"),
        (vec![vec![null(), null(), receipt(0x11, 1)], vec![null(), null(), receipt(0x11, 1)]], 3_000, "Included { status: 1, block_number: 17 }"),
        (vec![vec![Say::Http(500)], vec![Say::Http(500)]], 500, "Unreachable"),
        (vec![vec![ok(r#"{"status":"0x1"}"#)], vec![Say::Http(500)]], 500, "NotYet"),
        (vec![vec![receipt(0x11, 1)]], 500, "Included { status: 1, block_number: 17 }"),
        (vec![vec![receipt(0x11, 1)], vec![null()]], 0, "Split"),
        (vec![vec![receipt(0x11, 1)], vec![null(), null(), receipt(0x11, 1)]], 0, "Included { status: 1, block_number: 17 }"),
        (vec![vec![null()], vec![null()]], 0, "NotYet"),
    ] {
        let b = waiting(says.clone(), wait);
        assert!(b.said[0].starts_with(&format!("Receipt({want}")), "{says:?} in {wait}: {}", b.said[0]);
    }
}

#[test]
fn after_a_broadcast_the_head_is_watched_until_it_passes() {
    let echo = quoted(&encode(&hash()));
    let w = World::new(1, 2, move |a| match a.method {
        "eth_chainId" => (20 * (a.node as u64 + 1), quoted("0x1")),
        "eth_sendRawTransaction" => (10, echo.clone()),
        "eth_blockNumber" => (25 * (a.node as u64 + 1), quoted(if a.nth < 3 { "0x40" } else { "0x41" })),
        _ => (25 * (a.node as u64 + 1), if a.nth == 0 { ok("null") } else { receipt(0x41, 1) }),
    });
    let b = both(&w, &[Question::Head, Question::Send { raw: signed(), every: false }, Question::Receipt { tx: hash(), wait: Duration::from_secs(3), beats: vec![Duration::from_millis(150)] }, Question::Head]);
    assert_eq!(b.said[2], "Receipt(Included { status: 1, block_number: 65 })");
    assert_eq!(b.said[3], "Head { block: 65, nodes: 2 }", "what is read next is no older than the block that carried it");
    assert_eq!(b.asked("n0", "eth_getTransactionReceipt"), 2, "the receipt is not asked while no block came");
}

#[test]
fn a_read_after_a_receipt_waits_for_a_head_that_reached_it() {
    let w = |after: usize| World::new(1, 2, move |a| match a.method {
        "eth_chainId" => (20 * (a.node as u64 + 1), quoted("0x1")),
        "eth_blockNumber" => (25 * (a.node as u64 + 1), quoted(if a.nth < after { "0x10" } else { "0x11" })),
        _ => (25 * (a.node as u64 + 1), receipt(0x11, 1)),
    });
    let q = [Question::Receipt { tx: [0xab; 32], wait: Duration::from_secs(1), beats: vec![] }, Question::Head];
    let b = both(&w(4), &q);
    assert_eq!(b.said[1], "Head { block: 17, nodes: 2 }");
    let b = both(&w(99), &q);
    assert!(b.said[1].starts_with("DISAGREE") && b.said[1].contains("1 blocks behind 17"), "{}", b.said[1]);
    assert_eq!(b.asked("n0", "eth_blockNumber"), 31);
}

#[test]
fn unsigned_bytes_and_what_is_read_back_of_signed_ones_are_theirs() {
    let raw = signed();
    let (ours, from) = Unsigned::of_raw(&raw).expect("read");
    let (theirs, their_from) = zikaron_anchor::send::Unsigned::of_raw(&raw).expect("read");
    assert_eq!((ours.payload(), from), (theirs.payload(), their_from));
    let own = Own::of_raw(&raw).expect("read");
    assert_eq!((own.nonce, own.tx, own.from), (3, hash(), Some(from)));
}
