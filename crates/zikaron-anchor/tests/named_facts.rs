use zikaron::json::Value;
use zikaron_anchor::judge::{self, Missing, NoReading, Rule};
use zikaron_anchor::wire::{self, W};

fn w(s: &str) -> W {
    wire::parse(s.as_bytes()).expect("a wire value")
}

fn hash() -> Value {
    Value::Arr(vec![Value::Str(format!("0x{}", "ab".repeat(32)))])
}

const METHODS: [&str; 9] = ["eth_blockNumber", "eth_getTransactionCount", "eth_estimateGas", "eth_getBlockByNumber", "eth_feeHistory", "eth_getTransactionByHash", "eth_getTransactionReceipt", "eth_call", "eth_getLogs"];

#[test]
fn a_method_with_members_it_may_lack_reads_its_facts_and_those_members() {
    let p = hash();
    let mut with_maybe = 0;
    for method in METHODS {
        let Rule::Facts(facts) = judge::rule_of(method, &p) else { continue };
        let maybe = judge::maybe_of(method);
        if maybe.is_empty() {
            assert_eq!(judge::facts_of(method, &p), Some(facts), "{method}");
            continue;
        }
        with_maybe += 1;
        let mut want: Vec<&str> = facts.iter().chain(maybe).copied().collect();
        want.sort_unstable();
        want.dedup();
        let read = judge::facts_of(method, &p).expect("facts");
        assert_eq!(read.to_vec(), want, "{method}: its facts and the members it may lack, each once, in order");
        assert!(std::ptr::eq(read, judge::facts_of(method, &p).expect("facts")), "{method}: worked out once");
    }
    assert_eq!(with_maybe, 1);
    assert_eq!(judge::facts_of("eth_getTransactionReceipt", &p).map(<[&str]>::to_vec), Some(vec!["blockNumber", "l1Fee", "status"]));
    let receipt = w("{\"status\":\"0x1\",\"l1Fee\":\"0x10\",\"logs\":[],\"blockNumber\":\"0x5\",\"gasUsed\":\"0x5208\"}");
    let read = judge::read_as_decided("eth_getTransactionReceipt", &p, &receipt).expect("read");
    assert_eq!(String::from_utf8_lossy(&zikaron::json::canon_bytes(&read)), "{\"blockNumber\":\"0x5\",\"l1Fee\":\"0x10\",\"status\":\"0x1\"}");
}

fn answers(rows: &[(&str, &str)]) -> Vec<(String, Result<W, Missing>)> {
    rows.iter().map(|(n, a)| (n.to_string(), Ok(w(a)))).collect()
}

const TX_A: &str = "{\"blockNumber\":\"0x5\",\"value\":\"0x64\",\"input\":\"0x\",\"from\":\"0x01\"}";
const TX_B: &str = "{\"blockNumber\":\"0x5\",\"value\":\"0x64\",\"input\":\"0xff\",\"gas\":\"0x1\"}";
const TX_C: &str = "{\"blockNumber\":\"0x5\",\"value\":\"0x65\",\"input\":\"0x\"}";

#[test]
fn named_facts_agreed_by_the_nodes_are_read_and_a_difference_in_them_is_not() {
    let facts = ["blockNumber", "value"];
    assert_eq!(judge::read_named(&facts, &w(TX_A)).map(|v| String::from_utf8_lossy(&zikaron::json::canon_bytes(&v)).into_owned()), Some("{\"blockNumber\":\"0x5\",\"value\":\"0x64\"}".to_string()));
    let j = judge::judge_named(&facts, answers(&[("http://a", TX_A), ("http://b", TX_B)])).expect("agreed on the facts named");
    assert_eq!(j.value.member("value").and_then(Value::as_str), Some("0x64"));
    assert!(j.value.member("input").is_none() && j.value.member("from").is_none(), "only the facts named: {:?}", j.value);
    assert_eq!((j.sources.len(), j.single_source), (2, false));
    assert!(matches!(judge::judge_named(&facts, answers(&[("http://a", TX_A), ("http://c", TX_C)])), Err(NoReading::Differ(_))), "one fact differs: no reading");
    let j = judge::judge_named(&facts, answers(&[("http://a", TX_A), ("http://b", TX_B), ("http://c", TX_C)])).expect("two alike stand");
    assert_eq!(j.sources, vec!["http://a".to_string(), "http://b".to_string()]);
    assert!(judge::judge_named(&["input"], answers(&[("http://a", TX_A), ("http://b", TX_B)])).is_err(), "what they differ on, named, is no reading");
}

#[test]
fn a_named_fact_no_node_carries_is_left_out_and_an_answer_that_cannot_be_read_is_missing() {
    let j = judge::judge_named(&["blockNumber", "notAMember"], answers(&[("http://a", TX_A), ("http://b", TX_B)])).expect("read");
    assert_eq!(String::from_utf8_lossy(&zikaron::json::canon_bytes(&j.value)), "{\"blockNumber\":\"0x5\"}", "a fact no node carries is absent, not null");
    let j = judge::judge_named(&["value"], answers(&[("http://a", TX_A), ("http://b", "{\"value\":99999999999999999999}")])).expect("one node read");
    assert!(j.single_source);
    assert!(matches!(j.missing.as_slice(), [(n, Missing::Unreadable(_))] if n == "http://b"), "{:?}", j.missing);
    match judge::judge_named(&["value"], vec![("http://a".to_string(), Err(Missing::Unreadable("x".into())))]) {
        Err(NoReading::NoneAnswered(m)) => assert_eq!(m.len(), 1),
        other => panic!("no node read: {:?}", other.map(|j| j.value)),
    }
}

#[test]
fn an_empty_answer_beside_one_given_is_not_yet_and_no_difference() {
    let facts = ["blockNumber", "value"];
    match judge::judge_named(&facts, answers(&[("http://a", TX_A), ("http://b", "null")])) {
        Err(NoReading::NotYet { has, not_yet }) => assert_eq!((has, not_yet), (vec!["http://a".to_string()], vec!["http://b".to_string()])),
        x => panic!("victim: one whose bridge record is read while a node is a beat behind: {x:?}"),
    }
    let pending = "{\"blockNumber\":null,\"value\":\"0x64\"}";
    assert!(matches!(judge::judge_named(&facts, answers(&[("http://a", TX_A), ("http://b", pending)])), Err(NoReading::NotYet { .. })), "a transaction in no block yet");
    let j = judge::judge_named(&facts, answers(&[("http://a", TX_A), ("http://b", TX_B), ("http://c", "null")])).expect("two alike");
    assert!(!j.single_source && j.sources.len() == 2);
    assert!(matches!(judge::judge_named(&facts, answers(&[("http://a", TX_A), ("http://c", TX_C), ("http://b", "null")])), Err(NoReading::Differ(_))), "two that differ still differ");
    let j = judge::judge_named(&facts, answers(&[("http://a", "null"), ("http://b", "null")])).expect("none has it");
    assert_eq!((j.value, j.single_source), (zikaron::json::Value::Null, false));
}
