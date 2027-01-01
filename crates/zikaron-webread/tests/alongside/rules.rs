use zikaron::json::Value;
use zikaron_anchor as theirs;
use zikaron_webread as ours;
use zikaron_webread::FactTables;

const METHODS: [&str; 24] = [
    "eth_blockNumber", "eth_getTransactionCount", "eth_estimateGas", "eth_getBlockByNumber", "eth_getBlockByHash", "eth_feeHistory", "eth_getTransactionByHash", "eth_getTransactionReceipt", "eth_getLogs", "eth_getProof", "eth_gasPrice", "eth_maxPriorityFeePerGas", "eth_chainId", "eth_call", "eth_getCode", "eth_getBalance", "eth_getStorageAt", "eth_getBlockReceipts", "eth_getRawTransactionByHash", "eth_sendRawTransaction", "eth_syncing", "net_version", "debug_traceTransaction", "eth_unknown",
];

fn params() -> Vec<Value> {
    [r#"[]"#, r#"["latest",false]"#, r#"["0x40",false]"#, r#"["pending",false]"#, r#"["0x","latest"]"#, r#"[{"to":"0x01"},"0x40"]"#, r#"[{"to":"0x01"},"latest"]"#, r#"[{"fromBlock":"0x1","toBlock":"0x9"}]"#, r#"["0x14","0x40",[50]]"#, r#"{}"#].iter().map(|p| zikaron::json::parse(p.as_bytes()).unwrap()).collect()
}

fn named(r: &ours::judge::Rule) -> String {
    format!("{r:?}")
}

#[test]
fn every_method_is_judged_by_the_same_rule_over_the_same_members() {
    let tables = FactTables::default();
    for m in METHODS {
        for p in params() {
            assert_eq!(named(&ours::judge::rule_of(&tables, m, &p)), format!("{:?}", theirs::judge::rule_of(m, &p)), "{m} {p:?}");
            assert_eq!(ours::judge::facts_of(&tables, m, &p), theirs::judge::facts_of(m, &p).map(<[_]>::to_vec), "{m} {p:?}");
            assert_eq!(ours::patience::block_asked(m, &p), theirs::patience::block_asked(m, &p), "{m} {p:?}");
        }
        assert_eq!(ours::judge::maybe_of(&tables, m), theirs::judge::maybe_of(m), "{m}");
    }
    assert_eq!(ours::judge::NOT_YET_METHODS, theirs::judge::NOT_YET_METHODS);
    assert_eq!(ours::judge::NOT_YET_PAUSES, theirs::judge::NOT_YET_PAUSES);
}

#[test]
fn the_numbers_a_read_goes_by_are_the_same() {
    use std::time::Duration;
    assert_eq!(ours::MAX_ANSWER, theirs::rpc::Limits::from_vars(|_| None).max_answer);
    assert_eq!(theirs::rpc::Limits::from_vars(|_| None).deadline, Duration::from_secs(30));
    assert_eq!(ours::send::ONE_ASK, theirs::send::ONE_ASK);
    assert_eq!(ours::endpoints::GRACE_LEAST, theirs::endpoints::GRACE_LEAST);
    assert_eq!((ours::endpoints::REST_FIRST, ours::endpoints::REST_MOST), (theirs::endpoints::REST_FIRST, theirs::endpoints::REST_MOST));
    assert_eq!((ours::action::ASKS_DEFAULT, ours::action::ASKS_MIN, ours::action::ASKS_MAX), (theirs::action::ASKS_DEFAULT, theirs::action::ASKS_MIN, theirs::action::ASKS_MAX));
    assert_eq!((ours::node::FLOOR_TICK, ours::node::FLOOR_TICKS), (theirs::node::FLOOR_TICK, theirs::node::FLOOR_TICKS));
    assert_eq!(ours::send::RECEIPT_BACKOFF, theirs::send::RECEIPT_BACKOFF);
    assert_eq!(format!("{:?}", ours::patience::TABLE), format!("{:?}", theirs::patience::TABLE));
    let listed: Vec<u64> = theirs::deploy::ROWS.iter().map(|r| r.chain_id).collect();
    assert_eq!(ours::deploy::BLOCK_MS.map(|(c, _)| c).to_vec().len(), listed.len());
    for chain in listed.into_iter().chain([31_337, 0, u64::MAX]) {
        assert_eq!(ours::deploy::block_ms(chain), theirs::deploy::block_ms(chain), "{chain}");
        assert_eq!(ours::node::head_lag(chain), theirs::node::head_lag(chain), "{chain}");
        assert_eq!(ours::settled::margin_of(chain), theirs::settled::margin_of(chain), "{chain}");
        for behind in [0, 1, 40, 5_000] {
            assert_eq!(ours::scan::index_tail_pauses(chain, behind), theirs::scan::index_tail_pauses(chain, behind));
        }
    }
}

const ANSWERS: [&str; 20] = [
    "null", "\"0x40\"", "\"0x41\"", "\"0x040\"", "\"0xAB\"", "\"0xab\"", "\"0x\"", "\"latest\"", "7", "-7", "9007199254740993", "[]", "[1]", "true",
    r#"{"blockNumber":"0x40","from":"0x01","input":"0x","status":"0x1","number":"0x40","baseFeePerGas":"0x7"}"#,
    r#"{"blockNumber":"0x40","from":"0x01","input":"0x","status":"0x1","number":"0x40","baseFeePerGas":"0x7","l1Fee":"0x5","extra":[1]}"#,
    r#"{"blockNumber":"0x40","from":"0x01","input":"0x","status":"0x1","number":"0x40","baseFeePerGas":"0x7","l1Fee":"0x6"}"#,
    r#"{"blockNumber":null,"from":"0x01","input":"0x"}"#,
    r#"{"blockNumber":"0x41","status":"0x0","number":"0x41","baseFeePerGas":"0x8","gas":-1}"#,
    r#"{"reward":[["0x5"],["0x0"],["0x3"]]}"#,
];

fn said<J: std::fmt::Debug, N: std::fmt::Debug>(r: Result<J, N>) -> String {
    match r {
        Ok(j) => format!("{j:?}"),
        Err(n) => format!("{n:?}"),
    }
}

#[test]
fn any_set_of_answers_is_judged_the_same() {
    let tables = FactTables::default();
    let urls = ["https://a.test/", "https://b.test/", "https://b.test/k", "https://a.test:443/"];
    let errors = [r#"{"code":-32000,"message":"header not found"}"#, r#"{"code":3,"message":"execution reverted"}"#, r#"{"code":-32005,"message":"rate limit"}"#];
    let mut seed = 7u64;
    let mut roll = |n: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as usize % n
    };
    let params = params();
    let mut outcomes = std::collections::BTreeSet::new();
    for _ in 0..60_000 {
        let (m, p) = (METHODS[roll(16)], &params[roll(params.len())]);
        let near = roll(ANSWERS.len());
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for url in urls.iter().take(1 + roll(4)) {
            let pick = roll(ANSWERS.len() + 8);
            if pick < errors.len() {
                a.push((url.to_string(), Err(ours::judge::Missing::Trouble(ours::rpc::Trouble::Node(errors[pick].into())))));
                b.push((url.to_string(), Err(theirs::judge::Missing::Trouble(theirs::rpc::Trouble::Node(errors[pick].into())))));
            } else {
                let text = ANSWERS[if pick < 14 { near } else { pick % ANSWERS.len() }];
                a.push((url.to_string(), Ok(ours::wire::parse(text.as_bytes()).unwrap())));
                b.push((url.to_string(), Ok(theirs::wire::parse(text.as_bytes()).unwrap())));
            }
        }
        let floor = [None, Some(0x41)][roll(2)];
        assert_eq!(ours::judge::enough(&tables, m, p, &a, floor), theirs::judge::enough(m, p, &b, floor), "{m} {p:?} {b:?}");
        let one = said(ours::judge::judge_read(&tables, m, p, a.clone()));
        assert_eq!(one, said(theirs::judge::judge_read(m, p, b.clone())), "{m} {p:?} {b:?}");
        outcomes.insert(one.split(['{', '(']).next().unwrap_or_default().to_string());
        assert_eq!(said(ours::judge::judge_settled(&tables, m, p, a.clone())), said(theirs::judge::judge_settled(m, p, b.clone())), "{m} {p:?} {b:?}");
        let facts = ["blockNumber", "from"];
        assert_eq!(said(ours::judge::judge_named(&facts, a)), said(theirs::judge::judge_named(&facts, b)), "{m} {p:?}");
    }
    assert_eq!(outcomes.len(), 4, "a reading, a disagreement, not yet and none answered were all met: {outcomes:?}");
}

#[test]
fn what_a_node_says_is_sorted_the_same() {
    let words = ["insufficient funds for gas", "nonce too low", "already known", "replacement transaction underpriced", "intrinsic gas too low", "execution reverted: x", "rate limit exceeded", "query returned more than 10000 results", "limit exceeded: at most 500 blocks", "method not found", "unauthorized", "invalid chain id", "header not found", "Unknown block", "internal error", "exceed maximum block range", ""];
    for w in words {
        for code in [-32000i64, -32005, -32601, -32602, -32603, 3, 4444] {
            for data in ["", r#","data":"0x08c379a0000000000000000000000000000000000000000000000000000000000000002000000000000000000000000000000000000000000000000000000000000000026869000000000000000000000000000000000000000000000000000000000000""#, r#","data":"0x4e487b710000000000000000000000000000000000000000000000000000000000000011""#, r#","data":"0x""#] {
                let text = format!(r#"{{"code":{code},"message":"{w}"{data}}}"#);
                let (a, b) = (ours::rpc::Trouble::Node(text.clone()), theirs::rpc::Trouble::Node(text.clone()));
                assert_eq!(format!("{:?}", ours::said::refusal(&a)), format!("{:?}", theirs::said::refusal(&b)), "{text}");
                assert_eq!(format!("{:?}", ours::said::reverted(&text)), format!("{:?}", theirs::said::reverted(&text)), "{text}");
                assert_eq!((ours::said::refused_outright(&a), ours::said::block_not_there(&a), format!("{:?}", ours::patience::class_of(&a))), (theirs::said::refused_outright(&b), theirs::said::block_not_there(&b), format!("{:?}", theirs::patience::class_of(&b))), "{text}");
                for m in ["eth_getLogs", "eth_call"] {
                    assert_eq!((ours::patience::asked_again(m, &a), ours::patience::lacks_the_method(m, &a)), (theirs::patience::asked_again(m, &b), theirs::patience::lacks_the_method(m, &b)), "{m} {text}");
                }
                assert_eq!(ours::node::code_of(&a).as_str(), theirs::node::said_trouble("https://a.test", &b).code.as_str(), "{text}");
            }
        }
    }
    for s in [200u16, 301, 400, 401, 403, 404, 413, 429, 500, 503, 599] {
        let (a, b) = (ours::rpc::status("https://a.test", s), theirs::rpc::status("https://a.test", s));
        assert_eq!((ours::node::code_of(&a).as_str(), format!("{:?}", ours::patience::class_of(&a))), (theirs::node::said_trouble("https://a.test", &b).code.as_str(), format!("{:?}", theirs::patience::class_of(&b))), "{s}");
    }
}

#[test]
fn addresses_are_one_place_or_two_as_theirs_are() {
    for u in ["https://A.test", "https://a.test:443/", "http://a.test:80", "https://a.test/K", "https://a.test/k?x=1", "https://a.test?x", "https://[::1]:8545", "https://[0:0:0:0:0:0:0:1]:8545", "https://u@a.test", "https://a.test:", "https://:1", "ws://a.test", " https://a.test ", "https://a b.test", ""] {
        assert_eq!(ours::endpoints::place_of(u), theirs::endpoints::place_of(u), "{u:?}");
        assert_eq!(ours::address::read_address(u).map(|t| (t.host.clone(), t.port, t.path.clone(), t.url())).map_err(|e| format!("{e:?}")), theirs::rpc::read_address(u).map(|t| (t.host.clone(), t.port, t.path.clone(), t.url())).map_err(|e| format!("{e:?}")), "{u:?}");
    }
}

#[test]
fn a_header_an_account_and_a_transaction_are_proved_as_theirs_are() {
    let kept = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../zikaron-anchor/src/ahead/sepolia.json")).expect("the recorded blocks");
    let (a, b) = (ours::wire::parse(&kept).expect("json"), theirs::wire::parse(&kept).expect("json"));
    let mut met = [0usize; 3];
    walk(&a, &b, &mut met);
    assert!(met[0] > 0 && met[1] > 0, "blocks and account proofs were met: {met:?}");
}

fn walk(a: &ours::wire::W, b: &theirs::wire::W, met: &mut [usize; 3]) {
    if a.member("stateRoot").is_some() {
        let hash: [u8; 32] = a.member("hash").and_then(|h| h.as_str()).and_then(zikaron::hexfmt::decode).and_then(|h| h.try_into().ok()).expect("a hash");
        let read = ours::proof::header_of(a, &hash);
        assert_eq!(format!("{read:?}"), format!("{:?}", theirs::ahead::header_of(b, &hash)));
        assert!(read.is_ok() && ours::proof::header_of(a, &[0; 32]).is_err());
        met[0] += 1;
    }
    if let Some(nodes) = a.member("accountProof").and_then(|p| p.as_arr()) {
        let nodes: Vec<Vec<u8>> = nodes.iter().filter_map(|n| n.as_str().and_then(zikaron::hexfmt::decode)).collect();
        let root = nodes.first().map(|n| zikaron::cryptox::keccak256(n)).unwrap_or_default();
        for who in [a.member("address").and_then(|x| x.as_str()).and_then(zikaron::hexfmt::decode).and_then(|x| x.try_into().ok()).unwrap_or([0; 20]), [1; 20]] {
            assert_eq!(ours::proof::code_in(&root, &who, &nodes).ok(), theirs::ahead::code_in(&root, &who, &nodes).ok());
            let key = zikaron::cryptox::keccak256(&who);
            assert_eq!(ours::proof::verify(&root, &key, &nodes), theirs::ahead::verify(&root, &key, &nodes));
        }
        met[1] += 1;
    }
    if a.member("r").is_some() && a.member("input").is_some() {
        assert_eq!(format!("{:?}", ours::tx::read(a)), format!("{:?}", theirs::tx::read(b)));
        met[2] += 1;
    }
    match (&a.body, &b.body) {
        (ours::wire::Body::Arr(x), theirs::wire::Body::Arr(y)) => x.iter().zip(y).for_each(|(a, b)| walk(a, b, met)),
        (ours::wire::Body::Obj(x), theirs::wire::Body::Obj(y)) => x.iter().zip(y).for_each(|((_, a), (_, b))| walk(a, b, met)),
        _ => {}
    }
}
