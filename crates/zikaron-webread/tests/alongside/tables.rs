use crate::reads::{ask, chain_id};
use crate::world::{both, err, ok, quoted, Say, World};

pub fn tables(each: u64, limits: bool) {
    let lanes: Vec<_> = (0..12u64).map(|lane| std::thread::spawn(move || (0..each).for_each(|i| one(lane * 1_000 + i, limits)))).collect();
    let failed: Vec<String> = lanes.into_iter().filter_map(|l| l.join().err()).map(|e| e.downcast_ref::<String>().cloned().unwrap_or_default()).collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

fn one(seed: u64, limits: bool) {
    let mut s = seed.wrapping_add(1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mut roll = |n: usize| {
        s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (s >> 33) as usize % n
    };
    let receipt = r#"{"blockHash":"0x01","blockNumber":"0x40","status":"0x1","l1Fee":"0x5"}"#;
    let (method, params, values): (&str, &str, Vec<Say>) = match roll(7) {
        0 => ("eth_call", r#"[{"to":"0x01"},"0x40"]"#, vec![quoted("0x01"), quoted("0x02")]),
        1 => ("eth_getTransactionReceipt", r#"["0xab"]"#, vec![ok(receipt), ok("null"), ok(r#"{"blockNumber":"0x40","status":"0x0"}"#), ok(r#"{"blockNumber":"0x40","status":"0x1"}"#)]),
        2 => ("eth_getTransactionByHash", r#"["0xab"]"#, vec![ok(r#"{"blockNumber":"0x40","from":"0x01","input":"0x"}"#), ok("null"), ok(r#"{"blockNumber":null,"from":"0x01","input":"0x"}"#)]),
        3 => ("eth_getBlockByNumber", r#"["0x40",false]"#, vec![ok(r#"{"baseFeePerGas":"0x7","number":"0x40"}"#), ok("null"), ok(r#"{"baseFeePerGas":"0x8"}"#)]),
        4 => ("eth_getTransactionCount", r#"["0x01","latest"]"#, vec![quoted("0x5"), quoted("0x6"), ok("null")]),
        5 => ("eth_feeHistory", r#"["0x14","0x40",[50]]"#, vec![ok(r#"{"reward":[["0x5"]]}"#), ok(r#"{"reward":[["0x7"]]}"#), ok("{}")]),
        _ => ("eth_getBalance", r#"["0x01","0x40"]"#, vec![quoted("0x5"), quoted("0x6"), ok("null")]),
    };
    let mut troubles = vec![Say::Late, Say::Cut("reset"), Say::Http(404), err(-32000, "header not found"), err(-32000, "internal"), err(3, "execution reverted")];
    if limits {
        troubles = vec![Say::Late, Say::Http(429), Say::Http(502), err(-32005, "rate limit"), err(-32000, "internal"), err(-32601, "method not found")];
    }
    let nodes = 1 + roll(4);
    let mut order: Vec<u64> = (1..=nodes as u64).collect();
    for i in (1..nodes).rev() {
        order.swap(i, roll(i + 1));
    }
    let mut script = Vec::new();
    for _ in 0..nodes {
        let says: Vec<Say> = (0..1 + roll(3)).map(|_| if roll(5) < 2 { troubles[roll(troubles.len())].clone() } else { values[if roll(3) > 0 { 0 } else { roll(values.len()) }].clone() }).collect();
        script.push(says);
    }
    let head = ["0x3f", "0x40", "0x81"][roll(3)];
    let told = format!("{seed}: {method} {order:?} {script:?} head {head}");
    let w = World::new(1, nodes, move |a| match a.method {
        "eth_chainId" => {
            let (delay, say) = chain_id(a, 1);
            (if limits { delay * 4 } else { delay / 2 }, say)
        }
        "eth_blockNumber" => (10, quoted(head)),
        _ => (if limits { 180 } else { 45 } * order[a.node], script[a.node].get(a.nth).or(script[a.node].last()).unwrap().clone()),
    });
    if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| both(&w, &[ask(method, params)]))) {
        panic!("{told}\n{}", e.downcast_ref::<String>().cloned().unwrap_or_default());
    }
}
