use zikaron::json::Value;
use zikaron_anchor::judge::{self, FactTables, NoReading, Rule};
use zikaron_anchor::rpc::Trouble;
use zikaron_anchor::wire::{self, W};

fn w(text: &str) -> W {
    wire::parse(text.as_bytes()).expect("an answer")
}

fn said(a: &str, b: &str) -> Vec<(String, Result<W, Trouble>)> {
    vec![("http://a.example".into(), Ok(w(a))), ("http://b.example".into(), Ok(w(b)))]
}

#[test]
fn tables_given_once_are_what_every_answer_is_compared_by_and_one_left_empty_is_this_products_own() {
    let given = FactTables { block: &["gasUsed", "baseFeePerGas"], fee_history: &["oldestBlock", "reward"], receipt: &["blockNumber", "gasUsed", "status"], receipt_maybe: &["contractAddress"], ..FactTables::default() };
    assert!(judge::compare_by(given), "the first is taken");
    assert!(!judge::compare_by(FactTables::default()), "a second is refused");

    let none = Value::Arr(Vec::new());
    let block = Value::Arr(vec![Value::Str("0x40".into()), Value::Bool(false)]);
    assert_eq!(judge::rule_of("eth_getBlockByNumber", &block), Rule::Facts(given.block));
    assert_eq!(judge::rule_of("eth_getTransactionReceipt", &none), Rule::Facts(given.receipt));
    assert_eq!(judge::maybe_of("eth_getTransactionReceipt"), given.receipt_maybe);
    assert_eq!(judge::facts_of("eth_feeHistory", &none), Some(given.fee_history));
    assert_eq!(judge::rule_of("eth_getTransactionByHash", &none), Rule::Facts(&judge::TX_FACTS), "left empty");

    let (one, two) = ("{\"baseFeePerGas\":\"0x5\",\"gasUsed\":\"0x1\",\"number\":\"0x40\"}", "{\"baseFeePerGas\":\"0x5\",\"gasUsed\":\"0x2\",\"number\":\"0x40\"}");
    assert!(matches!(judge::judge("eth_getBlockByNumber", &block, said(one, two)), Err(NoReading::Differ(_))), "a field of the given table that differs: the answers differ; victim: a host that keeps whole blocks and would hold one of two");
    let same = judge::judge("eth_getBlockByNumber", &block, said(one, &one.replace("0x40", "0x41"))).expect("a field in no table may differ");
    assert!(!same.single_source && same.value.member("gasUsed").is_some() && same.value.member("number").is_none(), "{:?}", same.value);
    let receipt = |made: &str| format!("{{\"blockNumber\":\"0x5\",\"contractAddress\":\"{made}\",\"gasUsed\":\"0x1\",\"l1Fee\":\"0x9\",\"status\":\"0x1\"}}");
    let alike = judge::judge("eth_getTransactionReceipt", &none, said(&receipt("0x01"), &receipt("0x01"))).expect("alike");
    assert!(alike.value.member("contractAddress").is_some() && alike.value.member("l1Fee").is_none(), "{:?}", alike.value);
    let apart = judge::judge("eth_getTransactionReceipt", &none, said(&receipt("0x01"), &receipt("0x02"))).expect("a field that may be left out does not part them");
    assert!(apart.value.member("contractAddress").is_none(), "{:?}", apart.value);
}
