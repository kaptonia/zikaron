use crate::reads::{ask, chain_id};
use crate::world::{alone, err, ok, quoted, said_ours, Say, World};
use std::time::Duration;
use zikaron::hexfmt::encode;
use zikaron_webread::{FactTables, How, Question, Served, Silence, Told};

fn table(says: Vec<Say>) -> World {
    World::new(1, says.len(), move |a| if a.method == "eth_chainId" { chain_id(a, 1) } else { (40 * (a.node as u64 + 1), says[a.node].clone()) })
}

fn with(q: Question, how: How) -> Question {
    match q {
        Question::Ask { method, params, .. } => Question::Ask { method, params, how },
        other => other,
    }
}

const LOG_SEVEN: [&str; 7] = ["address", "blockNumber", "data", "logIndex", "topics", "transactionHash", "transactionIndex"];

const WIDE: FactTables = FactTables { block: &["baseFeePerGas", "number", "timestamp"], fee_history: &[], tx: &["blockNumber", "from", "input", "to", "value"], receipt: &["blockNumber", "contractAddress", "effectiveGasPrice", "gasUsed", "status"], receipt_maybe: &[], receipt_logs: &LOG_SEVEN };

#[test]
fn a_question_may_name_the_members_compared_down_to_a_receipts_logs() {
    let receipt = |data: &str, removed: bool, gas: &str| ok(&format!(r#"{{"blockNumber":"0x40","gasUsed":"{gas}","logs":[{{"address":"0x01","blockHash":"0x{gas}","blockNumber":"0x40","data":"{data}","logIndex":"0x0","removed":{removed},"topics":["0x07"],"transactionHash":"0x02","transactionIndex":"0x0"}}],"status":"0x1"}}"#));
    let q = |tables: FactTables| with(ask("eth_getTransactionReceipt", r#"["0xab"]"#), How { tables, ..How::default() });
    let said = |says: Vec<Say>, tables: FactTables| said_ours(&alone(&table(says), q(tables)).0);
    let apart = || vec![receipt("0x", false, "0x5"), receipt("0x01", false, "0x5")];
    assert!(said(apart(), FactTables::default()).starts_with(r#"{"blockNumber":"0x40","status":"0x1"} from 2"#), "as the desktop compares when none are named");
    assert!(said(apart(), WIDE).starts_with("DISAGREE"), "victim: one shown what one node alone says an event carried");
    let same = said(vec![receipt("0x", false, "0x5"), receipt("0x", true, "0x5")], WIDE);
    assert!(same.starts_with(r#"{"blockNumber":"0x40","gasUsed":"0x5","logs":[{"address":"0x01","blockNumber":"0x40","data":"0x","logIndex":"0x0","topics":["0x07"],"transactionHash":"0x02","transactionIndex":"0x0"}],"status":"0x1"} from 2 single=false"#), "{same}");
    assert!(said(vec![receipt("0x", false, "0x5"), receipt("0x", false, "0x6")], WIDE).starts_with("DISAGREE"));
    let block = |t: &str| ok(&format!(r#"{{"baseFeePerGas":"0x7","number":"0x40","timestamp":"{t}"}}"#));
    let at = |tables| with(ask("eth_getBlockByNumber", r#"["0x40",false]"#), How { tables, ..How::default() });
    assert!(said_ours(&alone(&table(vec![block("0x1"), block("0x2")]), at(WIDE)).0).starts_with("DISAGREE"));
    assert!(said_ours(&alone(&table(vec![block("0x1"), block("0x2")]), at(FactTables::default())).0).contains("from 2"));
}

#[test]
fn the_largest_may_be_taken_of_every_node_and_not_of_the_first_two() {
    let gas = |every| Question::Gas { call: zikaron::json::Value::Null, every };
    let world = || World::new(1, 3, |a| match a.method {
        "eth_chainId" => chain_id(a, 1),
        "eth_blockNumber" => (5, quoted("0x40")),
        _ => ([40, 80, 4_000][a.node], quoted(["0x5208", "0x6000", "0x9000"][a.node])),
    });
    assert_eq!(said_ours(&alone(&world(), gas(false)).0), "Gas(24576)");
    assert_eq!(said_ours(&alone(&world(), gas(true)).0), "Gas(36864)", "victim: a buyer whose first two nodes tell too little gas; the third is waited for past the grace");
    let slow = World::new(1, 2, |a| match a.method {
        "eth_chainId" => chain_id(a, 1),
        "eth_blockNumber" => (5, quoted("0x40")),
        _ => if a.node == 0 { (40, quoted("0x5208")) } else { (0, Say::Never) },
    });
    let (o, _) = alone(&slow, gas(true));
    assert_eq!(said_ours(&o), "Gas(21000)", "a node that never answers costs its own time and no more");
    let count = with(ask("eth_getTransactionCount", r#"["0x01","latest"]"#), How { every: true, ..How::default() });
    assert!(said_ours(&alone(&table(vec![quoted("0x5"), quoted("0x5"), quoted("0x9")]), count).0).starts_with(r#""0x9" from 3"#));
    let call = with(ask("eth_call", r#"[{"to":"0x01"},"0x40"]"#), How { every: true, ..How::default() });
    let (_, w) = alone(&table(vec![quoted("0x5"), quoted("0x5"), Say::Never]), call);
    assert_eq!(w.ours("eth_call"), 3, "a rule that takes no largest is not changed by it");
}

#[test]
fn a_broadcast_may_go_to_every_node_and_stand_on_any_that_took_it() {
    let raw = zikaron_anchor::send::sign_plain(&[7; 32], 1, [9; 20], 5, &[1], zikaron_anchor::send::Fees::fallback(), 3).expect("signed").0;
    let echo = quoted(&encode(&zikaron::cryptox::keccak256(&raw)));
    let sent = |says: Vec<Vec<Say>>, holds: &'static [usize]| {
        let raw = raw.clone();
        let n = says.len();
        let w = World::new(1, n, move |a| match a.method {
            "eth_chainId" => chain_id(a, 1),
            "eth_sendRawTransaction" => (10, says[a.node].get(a.nth).or(says[a.node].last()).unwrap().clone()),
            _ => (10, if holds.contains(&a.node) { ok(r#"{"hash":"0x01"}"#) } else { ok("null") }),
        });
        let (o, w) = alone(&w, Question::Send { raw, every: true });
        let Ok(Told::Sent(r)) = o.told else { panic!("{:?}", o.told) };
        (r, w.ours("eth_sendRawTransaction"))
    };
    let e = || vec![echo.clone()];
    let (r, asked) = sent(vec![e(), e(), vec![Say::Late]], &[]);
    let r = r.expect("taken");
    assert_eq!((r.took, r.refused.len(), asked), (vec![0, 1], 1, 3), "each node is given it");
    let (r, _) = sent(vec![vec![err(-32000, "insufficient funds")], e()], &[]);
    assert_eq!(r.expect("one is enough").took, [1]);
    let (r, _) = sent(vec![vec![err(-32000, "already known")], vec![Say::Late]], &[0]);
    assert_eq!(r.expect("the node that holds it took it").took, [0]);
    let (r, asked) = sent(vec![vec![Say::Http(429), Say::Http(429), Say::Http(429), echo.clone()]], &[]);
    assert_eq!((r.expect("after the first wait").took, asked), (vec![0], 4));
    let (r, asked) = sent(vec![vec![Say::Http(429)], vec![Say::Http(429)]], &[]);
    let r = r.expect_err("every one limited to the end");
    assert_eq!((r.trouble.code.as_str(), r.outright, asked), ("RATE_LIMITED", true, 2 * 3 * 4));
    let (r, _) = sent(vec![vec![err(-32000, "nonce too low")], vec![Say::Late]], &[]);
    assert!(!r.expect_err("unknown at one").outright, "victim: one told nothing went out while one node may hold it");
    let (r, _) = sent(vec![vec![err(-32000, "insufficient funds")], vec![err(-32000, "insufficient funds")]], &[]);
    assert!(r.expect_err("refused").outright);
    let (r, asked) = sent(vec![vec![quoted("0x01")], e()], &[]);
    assert_eq!((r.expect_err("a node that says another hash").trouble.code.as_str(), asked), ("UNREACHABLE", 1));
}

#[test]
fn an_answer_tells_what_each_node_said_and_why_the_silent_were_silent() {
    let says = vec![quoted("0x07"), Say::Late, Say::Cut("reset"), Say::Http(429), err(3, "execution reverted"), err(-32000, "busy"), ok("-1")];
    let (o, _) = alone(&table(says), ask("eth_call", r#"[{"to":"0x01"},"0x40"]"#));
    let Ok(Told::Reading(r)) = &o.told else { panic!("{:?}", o.told) };
    assert_eq!((r.sources.as_slice(), r.single_source, o.places, r.unanswered.len()), (&[0usize][..], true, 7, 6));
    let asked = o.asked.iter().rfind(|a| a.method == "eth_call").expect("asked");
    let told: Vec<Option<Silence>> = asked.nodes.iter().map(|(_, s)| match s {
        zikaron_webread::Said::None(m) => Some(Silence::of(m)),
        _ => None,
    }).collect();
    assert_eq!(told, [None, Some(Silence::Late), Some(Silence::Cut), Some(Silence::Limited), Some(Silence::Reverted), Some(Silence::Refused), None]);
    let w = World::new(1, 4, |a| if a.method == "eth_chainId" { (10 * (a.node as u64 + 1), [quoted("0x1"), quoted("0xa"), err(-32601, "method not found"), Say::Late][a.node].clone()) } else { (40, quoted("0x07")) });
    let (o, _) = alone(&w, Question::Head);
    assert_eq!(o.chains, [Served::Chain(1), Served::Chain(10), Served::NoName, Served::Unheard]);
    assert_eq!(o.left.len(), 1);
    let (o, _) = alone(&table(vec![quoted("0x07"), quoted("0x07"), Say::Never]), ask("eth_call", r#"[{"to":"0x01"},"0x40"]"#));
    let asked = o.asked.iter().rfind(|a| a.method == "eth_call").expect("asked");
    assert!(matches!(asked.nodes[2], (2, zikaron_webread::Said::Unwaited)), "one not waited for is told from one that failed");
}

#[test]
fn a_receipt_the_logs_and_a_number_tell_what_each_node_gave() {
    use zikaron_webread::send::Said;
    use zikaron_webread::LogsSaid;
    let receipt = Question::Receipt { tx: [7; 32], wait: Duration::from_millis(500), beats: vec![Duration::from_millis(100)] };
    let (o, _) = alone(&table(vec![ok(r#"{"blockNumber":"0x11","status":"0x0"}"#), Say::Http(500)]), receipt);
    let Ok(Told::Receipt { each, .. }) = o.told else { panic!("{:?}", o.told) };
    assert!(matches!(each.as_slice(), [(0, Said::Has((0, 17))), (1, Said::Failed(_))]), "victim: one who sends again on the word of a single node that it failed: {each:?}");
    let q = Question::Logs { filter: zikaron_webread::scan::LogFilter { addresses: vec![[1; 20]], topics: Vec::new() }, from: 0, to: 9 };
    let (o, _) = alone(&table(vec![ok("[]"), Say::Late, ok(r#"[{"blockNumber":"0x1"}]"#), ok("[]"), Say::Never]), q);
    let Ok(Told::Logs { each, .. }) = o.told else { panic!("{:?}", o.told) };
    assert!(matches!(each.as_slice(), [(0, LogsSaid::Read(0)), (1, LogsSaid::Refused(_)), (2, LogsSaid::Read(1)), (3, LogsSaid::Read(0)), (4, LogsSaid::Unwaited)]), "{each:?}");
    let (o, _) = alone(&table(vec![quoted("0x5"), Say::Late]), Question::Nonce { from: [1; 20], own: Vec::new() });
    let Ok(Told::Nonce { next, counts }) = o.told else { panic!("{:?}", o.told) };
    assert_eq!((next, counts.iter().map(|c| (c.node, c.latest, c.pending)).collect::<Vec<_>>()), (5, vec![(0, Some(5), Some(5)), (1, None, None)]));
    let (o, _) = alone(&table(vec![ok("null"), Say::Late]), Question::Held([7; 32]));
    assert_eq!(o.asked.last().map(|a| (a.method.as_str(), a.nodes.len())), Some(("eth_getTransactionByHash", 2)));
}

#[test]
fn a_question_may_be_given_its_own_time() {
    let w = World::new(1, 1, |a| if a.method == "eth_chainId" { chain_id(a, 1) } else { (8_000, quoted("0x07")) });
    let q = |within| with(ask("eth_getProof", r#"["0x01",[],"0x40"]"#), How { within, ..How::default() });
    assert!(said_ours(&alone(&w, q(None)).0).starts_with("NODE_TIMEOUT"));
    assert!(said_ours(&alone(&w, q(Some(Duration::from_secs(9)))).0).starts_with(r#""0x07""#));
}
