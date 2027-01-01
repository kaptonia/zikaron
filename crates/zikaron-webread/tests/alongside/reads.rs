use crate::world::{both, err, ok, quoted, Ask, Both, Say, World};
use zikaron_webread::{How, Question};

const NODE: Say = Say::Late;

pub fn chain_id(a: &Ask, chain: u64) -> (u64, Say) {
    (10 * (a.node as u64 + 1), quoted(&format!("0x{chain:x}")))
}

pub fn ask(method: &str, params: &str) -> Question {
    Question::Ask { method: method.into(), params: zikaron::json::parse(params.as_bytes()).expect("params"), how: How::default() }
}

fn table(chain: u64, says: Vec<Say>) -> World {
    World::new(chain, says.len(), move |a| if a.method == "eth_chainId" { chain_id(a, chain) } else { (40 * (a.node as u64 + 1), says[a.node].clone()) })
}

const CALL: &str = r#"[{"to":"0x01"},"0x40"]"#;

fn called(says: Vec<Say>) -> Both {
    both(&table(1, says), &[ask("eth_call", CALL)])
}

fn starts(b: &Both, want: &str) {
    assert!(b.said[0].starts_with(want), "{want}: {}", b.said[0]);
}

#[test]
fn one_node_answering_otherwise_is_outvoted_by_two_alike() {
    starts(&called(vec![quoted("0x01"), quoted("0x02"), quoted("0x02")]), r#""0x02" from 2 single=false"#);
    starts(&called(vec![quoted("0x02"), quoted("0x01"), quoted("0x02")]), r#""0x02" from 2 single=false"#);
    starts(&called(vec![quoted("0x01"), quoted("0x02")]), "DISAGREE");
    starts(&called(vec![quoted("0x01"), quoted("0x02"), quoted("0x03")]), "DISAGREE");
}

#[test]
fn four_nodes_in_two_pairs_answer_as_the_first_pair_in() {
    let b = called(vec![quoted("0x01"), quoted("0x02"), quoted("0x02"), quoted("0x01")]);
    starts(&b, r#""0x02" from 2 single=false"#);
    let b = called(vec![quoted("0x01"), quoted("0x02"), quoted("0x01"), quoted("0x02")]);
    starts(&b, r#""0x01" from 2 single=false"#);
}

#[test]
fn a_node_behind_is_told_by_the_time_between_blocks() {
    for (chain, lag, apart) in [(1u64, 64u64, false), (1, 65, true), (10, 64, false), (10, 65, true), (8_453, 640, false), (8_453, 641, true), (42_161, 512, false), (42_161, 513, true), (31_337, 64, false), (31_337, 65, true)] {
        let b = both(&table(chain, vec![quoted("0x1000"), quoted(&format!("0x{:x}", 0x1000 + lag))]), &[Question::Head]);
        assert_eq!(b.said[0].starts_with("DISAGREE"), apart, "chain {chain}, {lag} blocks: {}", b.said[0]);
    }
    let b = both(&table(1, vec![quoted("0x1000"), quoted("0x1000"), quoted("0x500")]), &[Question::Head]);
    assert_eq!(b.said[0], "Head { block: 4096, nodes: 2 }", "two together and a third far behind");
}

#[test]
fn a_node_alone_is_answered_with_and_marked_so() {
    for other in [Say::Http(500), Say::Cut("connection reset"), NODE, err(-32000, "internal"), Say::Never, err(-32601, "method not found"), Say::Http(403), quoted("0x01")] {
        let b = called(vec![quoted("0x07"), other.clone()]);
        let lone = other != quoted("0x01");
        assert_eq!(b.said[0].contains("single=true"), lone, "{other:?}: {}", b.said[0]);
    }
    starts(&called(vec![quoted("0x07")]), r#""0x07" from 1 single=true"#);
}

#[test]
fn no_answer_at_all_is_said_by_the_first_trouble_with_every_node_named() {
    for (says, code) in [
        (vec![NODE, NODE], "NODE_TIMEOUT"),
        (vec![Say::Cut("refused"), Say::Http(503)], "UNREACHABLE"),
        (vec![Say::Http(503), Say::Http(503), Say::Http(503)], "NODE_REFUSED"),
        (vec![Say::Http(429), Say::Http(429)], "RATE_LIMITED"),
        (vec![err(-32000, "header not found"), err(-32000, "header not found")], "NODE_REFUSED"),
        (vec![err(3, "execution reverted"), err(3, "execution reverted")], "CONTRACT_REFUSED"),
        (vec![err(-32601, "the method does not exist/is not available"), NODE], "METHOD_MISSING"),
    ] {
        starts(&called(says), code);
    }
}

#[test]
fn a_limit_an_error_and_a_revert_are_each_met_as_told() {
    let from = |first: Say, then: Say, times: usize| {
        World::new(1, 2, move |a| match a.method {
            "eth_chainId" => chain_id(a, 1),
            _ if a.node == 0 && a.nth < times => (30, first.clone()),
            _ if a.node == 0 => (30, then.clone()),
            _ => (400, quoted("0x07")),
        })
    };
    for (first, times, asked) in [(Say::Http(429), 1, 2), (Say::Http(429), 2, 3), (err(-32005, "rate limit exceeded"), 2, 3), (Say::Http(502), 1, 2)] {
        let b = both(&from(first.clone(), quoted("0x07"), times), &[ask("eth_call", CALL)]);
        starts(&b, r#""0x07" from 2 single=false"#);
        assert_eq!(b.asked("n0", "eth_call"), asked, "{first:?}");
    }
    let b = both(&from(err(-32000, "busy"), quoted("0x07"), 1), &[ask("eth_call", CALL)]);
    starts(&b, r#""0x07" from 2 single=false"#);
    assert_eq!(b.asked("n0", "eth_call"), 2, "asked once more when the round fell short");
    let b = both(&from(Say::Http(502), quoted("0x07"), 2), &[ask("eth_call", CALL)]);
    assert_eq!(b.asked("n0", "eth_call"), 2);
    let b = called(vec![err(3, "execution reverted"), quoted("0x07")]);
    starts(&b, r#""0x07" from 1 single=true"#);
    assert_eq!(b.asked("n0", "eth_call"), 1, "a revert is an answer to the question: not asked again");
}

#[test]
fn a_transaction_or_receipt_not_there_yet_is_asked_again() {
    let receipt = r#"{"blockHash":"0x0101","blockNumber":"0x40","l1Fee":"0x9","status":"0x1"}"#;
    let late = |after: usize| {
        World::new(1, 2, move |a| match a.method {
            "eth_chainId" => chain_id(a, 1),
            "eth_blockNumber" => (10 + 40 * a.node as u64, quoted("0x41")),
            _ if a.node == 0 || a.nth >= after => (20 + 40 * a.node as u64, ok(receipt)),
            _ => (60, ok("null")),
        })
    };
    let q = || ask("eth_getTransactionReceipt", r#"["0xab"]"#);
    for after in [1, 2, 4] {
        let b = both(&late(after), &[q()]);
        starts(&b, r#"{"blockNumber":"0x40","l1Fee":"0x9","status":"0x1"} from 2 single=false"#);
        assert_eq!(b.asked("n1", "eth_getTransactionReceipt"), after + 1);
    }
    let b = both(&late(9), &[q()]);
    starts(&b, "DISAGREE at https://");
    assert_eq!(b.asked("n1", "eth_getTransactionReceipt"), 5, "asked four times more, then told");
    let b = both(&table(1, vec![ok("null"), ok("null")]), &[q()]);
    starts(&b, "null from 2 single=false");
}

#[test]
fn a_receipt_no_longer_kept_is_told_from_one_not_there_yet_by_how_deep_it_is() {
    for (chain, margin) in [(1u64, 64u64), (10, 384), (8_453, 3_840), (42_161, 3_072)] {
        for (deep, kept) in [(margin, true), (margin + 1, false)] {
            let w = World::new(chain, 2, move |a| match a.method {
                "eth_chainId" => chain_id(a, chain),
                "eth_blockNumber" => (10 + 40 * a.node as u64, quoted(&format!("0x{:x}", 0x40 + deep))),
                _ if a.node == 0 => (20, ok(r#"{"blockNumber":"0x40","status":"0x1"}"#)),
                _ => (60, ok("null")),
            });
            let b = both(&w, &[ask("eth_getTransactionReceipt", r#"["0xab"]"#)]);
            assert_eq!(b.said[0].starts_with("DISAGREE"), kept, "chain {chain}, {deep} deep: {}", b.said[0]);
        }
    }
}

#[test]
fn a_block_a_node_has_not_reached_is_waited_for_and_one_it_passed_is_asked_once_more() {
    let world = |head: &'static str, says: Say| {
        World::new(1, 2, move |a| match a.method {
            "eth_chainId" => chain_id(a, 1),
            "eth_blockNumber" => (10 + 40 * a.node as u64, quoted(head)),
            _ if a.node == 0 => (20, ok(r#"{"baseFeePerGas":"0x7","number":"0x40"}"#)),
            _ => (60, says.clone()),
        })
    };
    let q = || ask("eth_getBlockByNumber", r#"["0x40",false]"#);
    for (head, says, asked) in [("0x3f", ok("null"), 5), ("0x40", ok("null"), 2), ("0x40", err(-32000, "header not found"), 10)] {
        let b = both(&world(head, says.clone()), &[q()]);
        starts(&b, r#"{"baseFeePerGas":"0x7"} from 1 single=true"#);
        assert_eq!(b.asked("n1", "eth_getBlockByNumber"), asked, "{head} {says:?}");
    }
}

#[test]
fn a_block_asked_by_its_hash_is_held_to_every_member() {
    let whole = r#"{"baseFeePerGas":"0x7","number":"0x40","extraData":"0x"}"#;
    let other = r#"{"baseFeePerGas":"0x7","number":"0x40","extraData":"0x01"}"#;
    let q = |m: &str, at: &str| ask(m, &format!("[\"{at}\",false]"));
    starts(&both(&table(1, vec![ok(whole), ok(other)]), &[q("eth_getBlockByHash", "0xab")]), "DISAGREE");
    starts(&both(&table(1, vec![ok(whole), ok(other)]), &[q("eth_getBlockByNumber", "0x40")]), r#"{"baseFeePerGas":"0x7"} from 2"#);
}

#[test]
fn two_paths_on_one_host_are_two_places_and_one_written_twice_is_one() {
    let at = |urls: [&str; 2]| World::at(1, urls.iter().map(|u| u.to_string()).collect(), Vec::new(), |a| if a.method == "eth_chainId" { chain_id(a, 1) } else { (30, quoted("0x07")) });
    starts(&both(&at(["https://#h.test/a", "https://#h.test/b"]), &[ask("eth_call", CALL)]), r#""0x07" from 2 single=false"#);
    starts(&both(&at(["https://#h.test/a", "HTTPS://#H.test:443/a"]), &[ask("eth_call", CALL)]), r#""0x07" from 1 single=true"#);
}

#[test]
fn a_node_of_another_chain_is_left_out_and_one_that_does_not_name_its_chain_is_kept() {
    let world = |says: Vec<Say>| World::new(1, says.len(), move |a| if a.method == "eth_chainId" { (10 + 40 * a.node as u64, says[a.node].clone()) } else { (30, quoted("0x07")) });
    let q = [ask("eth_call", CALL), Question::Nodes];
    let b = both(&world(vec![quoted("0x1"), quoted("0xa"), quoted("0x1")]), &q);
    starts(&b, r#""0x07" from 2 single=false"#);
    starts(&both(&world(vec![quoted("0xa"), quoted("0xa")]), &q), "WRONG_CHAIN");
    starts(&both(&world(vec![quoted("0x1"), err(-32601, "method not found")]), &q), r#""0x07" from 2 single=false"#);
    starts(&both(&world(vec![quoted("0x1"), quoted("mainnet")]), &q), r#""0x07" from 2 single=false"#);
    starts(&both(&world(vec![quoted("0x1"), Say::Late]), &q), r#""0x07" from 1 single=true"#);
    starts(&both(&world(vec![Say::Late, Say::Late]), &q), "NODE_TIMEOUT");
}

#[test]
fn a_node_whose_chain_was_not_waited_for_is_asked_it_before_its_first_question() {
    let world = |third: &'static str| World::new(1, 3, move |a| if a.method == "eth_chainId" { (if a.node == 2 { 90 } else { 10 }, quoted(if a.node == 2 { third } else { "0x1" })) } else { (30 + 40 * a.node as u64, if a.node == 0 { NODE } else { quoted("0x07") }) });
    let b = both(&world("0x1"), &[ask("eth_call", CALL)]);
    starts(&b, r#""0x07" from 2 single=false"#);
    let b = both(&world("0xa"), &[ask("eth_call", CALL)]);
    starts(&b, r#""0x07" from 1 single=true"#);
    assert!(b.said[0].contains("OTHER_CHAIN"), "{}", b.said[0]);
}

#[test]
fn the_time_of_a_block_the_balance_and_the_fees_read_alike() {
    let world = |odd: Option<&'static str>| {
        World::new(1, 3, move |a| {
            let said = match a.method {
                "eth_chainId" => return chain_id(a, 1),
                "eth_blockNumber" => quoted(&format!("0x{:x}", 0x40 + a.node)),
                "eth_getBalance" => quoted(if a.node == 0 { odd.unwrap_or("0x5") } else { "0x5" }),
                "eth_getBlockByNumber" => ok(&format!(r#"{{"baseFeePerGas":"0x3b9aca00","number":"0x4{}","timestamp":"0x6{}"}}"#, a.node, if odd.is_some() { a.node } else { 0 })),
                "eth_feeHistory" => ok(&format!(r#"{{"reward":[["0x{}"],["0x0"]]}}"#, a.node + 1)),
                _ => ok("null"),
            };
            (20 + 40 * a.node as u64, said)
        })
    };
    let all = [Question::Balance([7; 20]), Question::Fees, Question::HeadTime, Question::HeadTimeNow, Question::BlockTime(0x30), Question::Head];
    for odd in [None, Some("0x6"), Some("0xzz"), Some("0x100000000000000000000000000000000000")] {
        let b = both(&world(odd), &all);
        assert!(b.said[0].starts_with("5 \"0x5\" from 2"), "{odd:?}: {}", b.said[0]);
        assert!(b.said[1].starts_with("base=Some(1000000000)"), "{}", b.said[1]);
    }
}

#[test]
fn heights_and_times_that_are_no_heights_or_times_are_named() {
    for said in [quoted("0x10000000000000000"), quoted("latest"), ok("null"), ok("7"), ok("-1"), ok(r#"{"number":"0x1"}"#)] {
        both(&table(1, vec![said.clone(), quoted("0x40")]), &[Question::Head]);
        both(&table(1, vec![said.clone(), said.clone()]), &[Question::Head, Question::HeadTime, Question::BlockTime(3), Question::Fees, Question::Balance([1; 20])]);
    }
}

#[test]
fn a_transaction_held_by_one_by_none_or_unread_is_told_apart() {
    let tx = Question::Held([0xab; 32]);
    for (says, want) in [
        (vec![ok("null"), ok("null")], "Nobody"),
        (vec![ok("null"), NODE], "Unread"),
        (vec![NODE, ok("null"), ok(r#"{"hash":"0xab"}"#)], "Held"),
        (vec![ok("null"), ok("null"), NODE], "Nobody"),
        (vec![ok("null")], "Nobody"),
        (vec![quoted("0x"), ok("null")], "Unread"),
    ] {
        let b = both(&table(1, says.clone()), &[tx.clone()]);
        assert!(b.said[0].contains(want), "{says:?}: {}", b.said[0]);
    }
}

#[test]
fn addresses_that_do_not_read_and_an_empty_table_are_said() {
    let at = |urls: &[&str]| World::at(1, urls.iter().map(|u| u.to_string()).collect(), Vec::new(), |a| if a.method == "eth_chainId" { chain_id(a, 1) } else { (30, quoted("0x07")) });
    let (outcome, _) = crate::world::alone(&at(&[]), ask("eth_call", CALL));
    assert_eq!(outcome.told.map(|_| ()).map_err(|t| t.code.as_str()), Err("NO_ENDPOINT"));
    for bad in ["ftp://#a.test", "https://#a.test:99999", "https://", "not an address"] {
        let (outcome, _) = crate::world::alone(&at(&[bad]), ask("eth_call", CALL));
        assert_eq!(outcome.told.map(|_| ()).map_err(|t| t.code.as_str()), Err("SETTINGS_SHAPE"), "{bad}");
        let (outcome, _) = crate::world::alone(&at(&[bad, "https://#b.test"]), ask("eth_call", CALL));
        assert!(crate::world::said_ours(&outcome).starts_with(r#""0x07" from 1 single=true"#), "{bad}");
    }
}

#[test]
fn params_are_put_to_the_nodes_as_given() {
    let b = called(vec![quoted("0x07"), quoted("0x07")]);
    assert!(b.ours.iter().filter(|(_, m, _)| m == "eth_call").all(|(_, _, p)| zikaron::json::parse(p.as_bytes()).unwrap() == zikaron::json::parse(CALL.as_bytes()).unwrap()));
    assert_eq!(b.ours.iter().filter(|(_, m, _)| m == "eth_chainId").map(|(_, _, p)| p.as_str()).collect::<Vec<_>>(), ["[]", "[]"]);
}
