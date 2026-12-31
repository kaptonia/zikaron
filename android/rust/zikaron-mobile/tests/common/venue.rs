use std::collections::BTreeMap;

use super::*;

pub const SEPOLIA: u64 = 11_155_111;

const REVOCATION_CODE: &str = include_str!("../../../../../crates/zikaron-send/tests/data/ZikaronRevocation.runtime.hex");
const REGISTRY_CODE: &str = include_str!("../../../../../crates/zikaron-send/tests/data/ZikaronRegistry.runtime.hex");
const BOOK_CODE: &str = include_str!("../../../../../crates/zikaron-send/tests/data/SuccessionBook.runtime.hex");

#[derive(Default)]
struct Chain {
    head: u64,
    logs: Vec<Value>,
    txs: Vec<([u8; 32], Value, Value)>,
    nonces: Vec<([u8; 20], u64)>,
    pending: BTreeMap<[u8; 20], [u8; 20]>,
    root: BTreeMap<[u8; 20], [u8; 20]>,
    current: BTreeMap<[u8; 20], [u8; 20]>,
    spent: BTreeMap<[u8; 20], u128>,
    pool: Vec<Vec<u8>>,
    silent: bool,
}

const PURSE: u128 = 100_000_000_000_000_000_000;

#[derive(Clone)]
pub struct Venue {
    pub node: Node,
    chain: Arc<Mutex<Chain>>,
}

impl Chain {
    fn root_of(&self, who: &[u8; 20]) -> [u8; 20] {
        self.root.get(who).copied().unwrap_or(*who)
    }

    fn current_of(&self, root: &[u8; 20]) -> [u8; 20] {
        self.current.get(root).copied().unwrap_or(*root)
    }
}

impl Venue {
    pub fn silent(&self, on: bool) {
        let pool = {
            let mut c = self.chain.lock().unwrap();
            c.silent = on;
            std::mem::take(&mut c.pool)
        };
        for raw in pool {
            mine(&self.chain, &raw);
        }
    }

    pub fn grows(&self, blocks: u64) {
        self.chain.lock().unwrap().head += blocks;
    }

    pub fn in_office(&self, root: &str) -> String {
        hex(&self.chain.lock().unwrap().current_of(&a20(root).expect("an address")))
    }

    pub fn sent(&self) -> Vec<String> {
        self.node.sent()
    }
}

fn hex(b: &[u8]) -> String {
    zikaron::hexfmt::encode(b)
}

fn qty(n: u64) -> String {
    format!("\"0x{n:x}\"")
}

fn w32(a: &[u8; 20]) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[12..].copy_from_slice(a);
    w
}

fn a20(s: &str) -> Option<[u8; 20]> {
    zikaron::hexfmt::decode(s)?.try_into().ok()
}

fn number(v: Option<&Value>) -> Option<u64> {
    v.and_then(Value::as_str).and_then(|x| u64::from_str_radix(x.trim_start_matches("0x"), 16).ok())
}

pub fn venue() -> Venue {
    let deployed = [zikaron_anchor::deploy::ROWS.iter().find(|r| r.chain_id == SEPOLIA).map(|r| r.from_block), zikaron_anchor::revoke::row(SEPOLIA).map(|r| r.from_block), zikaron_anchor::book::from_block(SEPOLIA)];
    let start = deployed.into_iter().flatten().max().expect("the contracts' deployment blocks") + 64;
    let chain = Arc::new(Mutex::new(Chain { head: start, ..Default::default() }));
    let st = chain.clone();
    Venue { node: node_of(move |method, body| answer(&st, method, body)), chain }
}

pub fn in_venue(h: &mut app::handset::Hand, v: &Venue) {
    let row = zikaron_anchor::deploy::ROWS.iter().find(|r| r.chain_id == SEPOLIA).expect("the chain's row");
    let registry = app::key::Address::parse(row.registry).expect("the row's registry");
    let spec = format!("{SEPOLIA}={}", v.node.url);
    h.shell.commit_settings(|s| s.put_write_specs(SEPOLIA, registry, row.from_block, std::slice::from_ref(&spec))).expect("a chain");
    h.shell.endpoints = app::chainx::nodes_of(&h.shell.settings);
}

fn registry() -> [u8; 20] {
    a20(zikaron_anchor::deploy::ROWS.iter().find(|r| r.chain_id == SEPOLIA).expect("the chain's row").registry).expect("an address")
}

fn answer(st: &Arc<Mutex<Chain>>, method: &str, body: &str) -> Option<String> {
    let req = zikaron::json::parse(body.as_bytes()).unwrap_or(Value::Null);
    let params = req.member("params").and_then(Value::as_arr).cloned().unwrap_or_default();
    let venue = zikaron_anchor::revoke::venue(SEPOLIA).expect("the venue");
    let chain = st.lock().expect("the chain");
    Some(match method {
        "eth_chainId" => qty(SEPOLIA),
        "eth_blockNumber" => qty(chain.head),
        "eth_getBlockByNumber" => {
            let n = number(params.first()).unwrap_or(chain.head);
            format!("{{\"baseFeePerGas\":\"0x3b9aca00\",\"hash\":\"{}\",\"number\":\"0x{n:x}\",\"timestamp\":\"0x{:x}\"}}", hex(&zikaron::cryptox::keccak256(&n.to_be_bytes())), 1_800_000_000 + n % 100_000 * 12)
        }
        "eth_feeHistory" => "{\"oldestBlock\":\"0x3e\",\"gasUsedRatio\":[0.5,0.25,0.125],\"reward\":[[\"0x5f5e100\"],[\"0x5f5e100\"],[\"0x5f5e100\"]]}".into(),
        "eth_maxPriorityFeePerGas" => "\"0x5f5e100\"".into(),
        "eth_gasPrice" => "\"0x3b9aca00\"".into(),
        "eth_estimateGas" => qty(60_000),
        "eth_getBalance" => format!("\"0x{:x}\"", PURSE.saturating_sub(a20(&first(body)).and_then(|a| chain.spent.get(&a).copied()).unwrap_or(0))),
        "eth_getTransactionCount" => {
            let who = a20(&first(body));
            qty(chain.nonces.iter().find(|(a, _)| Some(*a) == who).map(|(_, n)| *n).unwrap_or(0))
        }
        "eth_getCode" => {
            let at = a20(&first(body));
            let code = if at == Some(venue.contract) {
                REVOCATION_CODE.trim()
            } else if at == Some(venue.book) {
                BOOK_CODE.trim()
            } else if at == Some(registry()) {
                REGISTRY_CODE.trim()
            } else {
                "0x"
            };
            format!("\"{code}\"")
        }
        "eth_call" => {
            let call = params.first();
            let to = call.and_then(|c| c.member("to")).and_then(Value::as_str).and_then(a20);
            let data = call.and_then(|c| c.member("data").or_else(|| c.member("input"))).and_then(Value::as_str).and_then(zikaron::hexfmt::decode).unwrap_or_default();
            if to != Some(venue.book) || data.len() != 36 {
                return Some("\"0x\"".into());
            }
            let who: [u8; 20] = data[16..36].try_into().unwrap_or([0u8; 20]);
            use zikaron_anchor::book::Call as B;
            let sel: [u8; 4] = data[..4].try_into().unwrap_or([0u8; 4]);
            let word = if sel == B::Current.selector() {
                w32(&chain.current_of(&chain.root_of(&who)))
            } else if sel == B::Root.selector() {
                w32(&chain.root_of(&who))
            } else if sel == B::Pending.selector() {
                w32(&chain.pending.get(&who).copied().unwrap_or_default())
            } else {
                let mut w = [0u8; 32];
                w[31] = u8::from(chain.root.contains_key(&who) || chain.current.contains_key(&who));
                w
            };
            format!("\"{}\"", hex(&word))
        }
        "eth_getLogs" => {
            let f = params.first();
            let addrs: Vec<String> = match f.and_then(|f| f.member("address")) {
                Some(Value::Arr(a)) => a.iter().filter_map(Value::as_str).map(str::to_ascii_lowercase).collect(),
                Some(Value::Str(a)) => vec![a.to_ascii_lowercase()],
                _ => Vec::new(),
            };
            let topics: Vec<Vec<String>> = f
                .and_then(|f| f.member("topics"))
                .and_then(Value::as_arr)
                .map(|t| {
                    t.iter()
                        .map(|x| match x {
                            Value::Str(s) => vec![s.to_ascii_lowercase()],
                            Value::Arr(a) => a.iter().filter_map(Value::as_str).map(str::to_ascii_lowercase).collect(),
                            _ => Vec::new(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            let from = number(f.and_then(|f| f.member("fromBlock"))).unwrap_or(0);
            let to = number(f.and_then(|f| f.member("toBlock"))).unwrap_or(u64::MAX);
            let picked: Vec<String> = chain
                .logs
                .iter()
                .filter(|l| {
                    let a = l.member("address").and_then(Value::as_str).unwrap_or_default().to_ascii_lowercase();
                    let b = number(l.member("blockNumber")).unwrap_or(0);
                    let ts: Vec<String> = l.member("topics").and_then(Value::as_arr).map(|t| t.iter().filter_map(Value::as_str).map(str::to_ascii_lowercase).collect()).unwrap_or_default();
                    (addrs.is_empty() || addrs.contains(&a)) && b >= from && b <= to && topics.iter().enumerate().all(|(i, want)| want.is_empty() || ts.get(i).is_some_and(|t| want.contains(t)))
                })
                .map(|l| String::from_utf8_lossy(&zikaron::json::canon_bytes(l)).to_string())
                .collect();
            format!("[{}]", picked.join(","))
        }
        "eth_getTransactionByHash" | "eth_getTransactionReceipt" => {
            let h: Option<[u8; 32]> = zikaron::hexfmt::decode(&first(body)).and_then(|b| b.try_into().ok());
            let found = chain.txs.iter().find(|(x, _, _)| Some(*x) == h).map(|(_, t, r)| if method == "eth_getTransactionByHash" { t.clone() } else { r.clone() });
            found.map(|v| String::from_utf8_lossy(&zikaron::json::canon_bytes(&v)).to_string()).unwrap_or_else(|| "null".into())
        }
        "eth_sendRawTransaction" => {
            let silent = chain.silent;
            drop(chain);
            let raw = zikaron::hexfmt::decode(&first(body)).unwrap_or_default();
            match silent {
                true => st.lock().expect("the chain").pool.push(raw.clone()),
                false => mine(st, &raw),
            }
            format!("\"{}\"", hex(&zikaron::cryptox::keccak256(&raw)))
        }
        _ => "null".into(),
    })
}

fn nonce_of(raw: &[u8]) -> u64 {
    let items = zikaron_anchor::rlp::decode_all(raw.get(1..).unwrap_or_default()).and_then(|i| i.list().map(|x| x.to_vec())).unwrap_or_default();
    items.get(1).and_then(|x| x.bytes()).map(|b| b.iter().fold(0u64, |n, x| (n << 8) | *x as u64)).unwrap_or(0)
}

fn mine(st: &Arc<Mutex<Chain>>, raw: &[u8]) {
    let Some(tx) = zikaron_anchor::tx::from_raw(raw) else { return };
    let Some(from) = tx.sender else { return };
    let venue = zikaron_anchor::revoke::venue(SEPOLIA).expect("the venue");
    let mut c = st.lock().expect("the chain");
    if c.txs.iter().any(|(h, _, _)| *h == tx.hash) {
        return;
    }
    c.head += 1;
    let block = c.head;
    let next = nonce_of(raw) + 1;
    match c.nonces.iter_mut().find(|(a, _)| *a == from) {
        Some((_, n)) => *n = (*n).max(next),
        None => c.nonces.push((from, next)),
    }
    let paid = zikaron_anchor::rlp::decode_all(raw.get(1..).unwrap_or_default()).and_then(|i| i.list().map(|x| x.to_vec())).and_then(|x| x.get(6).and_then(|v| v.bytes().map(|b| b.iter().fold(0u128, |n, x| (n << 8) | u128::from(*x)))));
    *c.spent.entry(from).or_default() += paid.unwrap_or(0) + if paid.unwrap_or(0) > 0 { 30_000_000_000_000 } else { 0 };
    let input = &tx.input;
    let word = |i: usize| -> [u8; 32] { input.get(i..i + 32).and_then(|w| w.try_into().ok()).unwrap_or([0u8; 32]) };
    let mut topics: Vec<Vec<[u8; 32]>> = Vec::new();
    let mut plain: Vec<Vec<[u8; 32]>> = Vec::new();
    if tx.to == Some(registry()) && input[..4] == zikaron_anchor::send::registry_calldata(&[])[..4] {
        let n = usize::from(word(36)[31]);
        plain.extend((0..n).map(|i| vec![zikaron_anchor::scan::topic0(), w32(&from), word(68 + 32 * i)]));
    }
    if tx.to == Some(registry()) && input[..4] == zikaron_anchor::send::registry_calldata(&[[0; 32]])[..4] {
        plain.push(vec![zikaron_anchor::scan::topic0(), w32(&from), word(4)]);
    }
    if tx.to == Some(venue.contract) && input.len() == 68 && input[..4] == zikaron_anchor::revoke::calldata(&[0; 32], &[0; 32])[..4] {
        topics.push(vec![zikaron_anchor::scan::topic0(), w32(&from), word(4)]);
        topics.push(vec![zikaron::cryptox::keccak256(zikaron_anchor::revoke::REVOKED_SIGNATURE.as_bytes()), w32(&from), word(36)]);
    }
    let mut book_log = None;
    if tx.to == Some(venue.book) && input.len() == 36 {
        use zikaron_anchor::book::Call as B;
        let who: [u8; 20] = input[16..36].try_into().unwrap_or([0u8; 20]);
        if input[..4] == B::Declare.selector() {
            c.pending.insert(from, who);
        } else if input[..4] == B::Accede.selector() && c.pending.get(&who) == Some(&from) {
            let root = c.root_of(&who);
            if c.current_of(&root) == who {
                c.root.insert(from, root);
                c.current.insert(root, from);
                c.pending.remove(&who);
                book_log = Some(vec![zikaron::cryptox::keccak256(b"Acceded(address,address,address)"), w32(&root), w32(&who), w32(&from)]);
            }
        }
    }
    let bh = Value::Str(hex(&zikaron::cryptox::keccak256(&block.to_be_bytes())));
    let q = |n: u64| Value::Str(format!("0x{n:x}"));
    let base = c.logs.len();
    let logs: Vec<Value> = topics
        .into_iter()
        .map(|t| (venue.contract, t))
        .chain(plain.into_iter().map(|t| (registry(), t)))
        .chain(book_log.map(|t| (venue.book, t)))
        .enumerate()
        .map(|(k, (from, t))| {
            Value::Obj(vec![
                ("address".into(), Value::Str(hex(&from))),
                ("blockHash".into(), bh.clone()),
                ("blockNumber".into(), q(block)),
                ("data".into(), Value::Str("0x".into())),
                ("logIndex".into(), q((base + k) as u64)),
                ("removed".into(), Value::Bool(false)),
                ("topics".into(), Value::Arr(t.iter().map(|x| Value::Str(hex(x))).collect())),
                ("transactionHash".into(), Value::Str(hex(&tx.hash))),
                ("transactionIndex".into(), q(0)),
            ])
        })
        .collect();
    c.logs.extend(logs.iter().cloned());
    let to = Value::Str(tx.to.map(|t| hex(&t)).unwrap_or_default());
    let items = zikaron_anchor::rlp::decode_all(raw.get(1..).unwrap_or_default()).and_then(|i| i.list().map(|x| x.to_vec())).unwrap_or_default();
    let field = |i: usize| items.get(i).and_then(|x| x.bytes()).map(|x| x.to_vec()).unwrap_or_default();
    let num = |i: usize| {
        let b = field(i);
        Value::Str(format!("0x{:x}", b.iter().fold(0u128, |n, x| (n << 8) | *x as u128)))
    };
    let t = Value::Obj(vec![
        ("accessList".into(), Value::Arr(Vec::new())),
        ("blockHash".into(), bh.clone()),
        ("blockNumber".into(), q(block)),
        ("chainId".into(), num(0)),
        ("from".into(), Value::Str(hex(&from))),
        ("gas".into(), num(4)),
        ("hash".into(), Value::Str(hex(&tx.hash))),
        ("input".into(), Value::Str(hex(&field(7)))),
        ("maxFeePerGas".into(), num(3)),
        ("maxPriorityFeePerGas".into(), num(2)),
        ("nonce".into(), num(1)),
        ("r".into(), Value::Str(hex(&field(10)))),
        ("s".into(), Value::Str(hex(&field(11)))),
        ("to".into(), Value::Str(hex(&field(5)))),
        ("transactionIndex".into(), q(0)),
        ("type".into(), Value::Str("0x2".into())),
        ("v".into(), num(9)),
        ("value".into(), num(6)),
        ("yParity".into(), num(9)),
    ]);
    let r = Value::Obj(vec![
        ("blockHash".into(), bh),
        ("blockNumber".into(), q(block)),
        ("effectiveGasPrice".into(), q(1_000_000_000)),
        ("from".into(), Value::Str(hex(&from))),
        ("gasUsed".into(), q(30_000)),
        ("logs".into(), Value::Arr(logs)),
        ("status".into(), q(1)),
        ("to".into(), to),
        ("transactionHash".into(), Value::Str(hex(&tx.hash))),
        ("transactionIndex".into(), q(0)),
    ]);
    c.txs.push((tx.hash, t, r));
}

pub fn again(h: app::handset::Hand, r: &std::path::Path) -> app::handset::Hand {
    drop(h);
    app::keybox::lock();
    let mut h = hand(r);
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"Unlock","pin":"{PIN}"}}"#))));
    quiet(&mut h);
    h
}

pub fn alerts(h: &mut app::handset::Hand) -> Vec<Value> {
    look(h, "home", "{}");
    assert!(ok(&ask(h, r#"{"do":"ReadChain"}"#)));
    quiet(h);
    look(h, "home", "{}");
    quiet(h);
    member(&look(h, "alerts", "{}"), "phone.rows").as_arr().cloned().expect("alerts")
}

pub fn turning(h: &mut app::handset::Hand, more: &str) -> Value {
    let asked = format!(r#"{{"card":"rotate"{more}}}"#);
    look(h, "settings", &asked);
    quiet(h);
    look(h, "settings", &asked);
    look(h, "send", &format!(r#"{{"x":""{more}}}"#)).member("rotation").cloned().expect("the key change")
}

pub fn all_sent(h: &mut app::handset::Hand) {
    for _ in 0..4 {
        look(h, "works", "{}");
        quiet(h);
        let n = h.shell.sendable_here();
        if n == 0 {
            break;
        }
        assert!(ok(&ask(h, &format!(r#"{{"do":"EstimateGas","count":{n}}}"#))));
        quiet(h);
        let a = ask(h, &format!(r#"{{"do":"SendBatch","count":{n}}}"#));
        assert!(ok(&a), "{a:?}");
        let landed = quiet(h);
        assert!(landed.iter().all(|x| !matches!(x.member("ok"), Some(Value::Bool(false)))), "{landed:?}");
    }
    assert!(ok(&ask(h, r#"{"do":"Audit"}"#)));
    quiet(h);
}

pub fn stepped(h: &mut app::handset::Hand, r: &Value) -> bool {
    let stage = said(r, "stage").to_string();
    let chain = member(r, "chainId").as_int().unwrap_or_default();
    let step = match stage.as_str() {
        "declare" | "accede" => format!(r#""step":"{stage}","chain":{chain}"#),
        "write" => r#""step":"write""#.to_string(),
        "sweep" => format!(r#""step":"leave","chain":{chain}"#),
        "anchoring" | "owed" => {
            all_sent(h);
            return true;
        }
        "behind" => {
            assert!(ok(&ask(h, r#"{"do":"Audit"}"#)));
            quiet(h);
            return true;
        }
        _ => return false,
    };
    let a = ask(h, &format!(r#"{{"do":"Rotate",{step}}}"#));
    assert!(ok(&a), "{stage}: {a:?}");
    quiet(h);
    true
}
