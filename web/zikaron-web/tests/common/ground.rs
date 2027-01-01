use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};
use zikaron::cryptox::{address_of_privkey, keccak256, sign_digest};
use zikaron::hexfmt::{decode, encode};
use zikaron::json::Value;
use zikaron_web::deploy::{row, Row};
use zikaron_webread::rlp;
use zikaron_webread::send::{Fees, Unsigned};
use zikaron_webread::Came;

pub const CHAIN: u64 = 1;
pub const BASE_FEE: u64 = 1_000_000_000;
pub const ETH: u128 = 1_000_000_000_000_000_000;
pub const BLOCK_SECS: u64 = 12;
const FIRST: u64 = 26_500_000;
const BEGAN: u64 = 1_798_700_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Say {
    Ok(String),
    Err(i64, String),
    Cut,
}

pub struct Ask<'a> {
    pub node: usize,
    pub method: &'a str,
    pub params: &'a Value,
    pub said: &'a Say,
}

type Bend = Box<dyn Fn(&Ask) -> Option<Say> + Send>;

#[derive(Clone)]
struct Mined {
    block: u64,
    from: [u8; 20],
    tx: Value,
    status: u64,
    logs: Vec<([u8; 20], Vec<[u8; 32]>)>,
}

struct State {
    now: u64,
    base: u64,
    bases: Vec<(u64, u64)>,
    hashes: BTreeMap<u64, [u8; 32]>,
    mined: BTreeMap<[u8; 32], Mined>,
    order: Vec<[u8; 32]>,
    pool: BTreeMap<[u8; 32], Mined>,
    mines: bool,
    reverts: bool,
    held: BTreeMap<[u8; 20], u128>,
    current: BTreeMap<[u8; 20], [u8; 20]>,
    codes: BTreeMap<[u8; 20], Vec<u8>>,
    bend: Option<Bend>,
    raws: Vec<Vec<u8>>,
}

#[derive(Clone)]
pub struct Ground {
    row: Row,
    state: Arc<Mutex<State>>,
}

fn code(hex: &str) -> Vec<u8> {
    decode(hex.trim()).expect("contract code")
}

fn at(hex: &str) -> [u8; 20] {
    decode(hex).and_then(|b| b.try_into().ok()).expect("an address")
}

pub fn padded(a: &[u8; 20]) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[12..].copy_from_slice(a);
    w
}

fn qty(n: impl Into<u128>) -> String {
    format!("\"0x{:x}\"", n.into())
}

pub fn signed(tx: &Unsigned, key: &[u8; 32]) -> Vec<u8> {
    let payload = tx.payload();
    let (r, s, v) = sign_digest(key, &keccak256(&payload)).expect("signs");
    let mut cells: Vec<Vec<u8>> = rlp::decode_all(&payload[1..]).expect("a list").list().expect("a list").iter().map(|i| i.bytes().map_or_else(|| rlp::list(&[]), rlp::bytes)).collect();
    cells.extend([rlp::scalar(&[v - 27]), rlp::scalar(&r), rlp::scalar(&s)]);
    [&[2u8][..], &rlp::list(&cells)].concat()
}

impl Default for Ground {
    fn default() -> Ground {
        let row = row(CHAIN).expect("a row");
        let codes = [
            (row.registry, include_str!("../../../../crates/zikaron-send/tests/data/ZikaronRegistry.runtime.hex")),
            (row.revocations, include_str!("../../../../crates/zikaron-send/tests/data/ZikaronRevocation.runtime.hex")),
            (row.book, include_str!("../../../../crates/zikaron-send/tests/data/SuccessionBook.runtime.hex")),
        ];
        let state = State {
            now: BEGAN,
            base: BASE_FEE,
            bases: vec![(0, BASE_FEE)],
            hashes: BTreeMap::new(),
            mined: BTreeMap::new(),
            order: Vec::new(),
            pool: BTreeMap::new(),
            mines: true,
            reverts: false,
            held: BTreeMap::new(),
            current: BTreeMap::new(),
            codes: codes.into_iter().map(|(a, c)| (at(a), code(c))).collect(),
            bend: None,
            raws: Vec::new(),
        };
        Ground { row, state: Arc::new(Mutex::new(state)) }
    }
}

impl State {
    fn head(&self) -> u64 {
        FIRST + (self.now - BEGAN) / BLOCK_SECS
    }

    fn mine(&mut self) {
        if !self.mines {
            return;
        }
        let head = self.head();
        let ripe: Vec<[u8; 32]> = self.pool.iter().filter(|(_, m)| m.block <= head).map(|(h, _)| *h).collect();
        for h in ripe {
            let m = self.pool.remove(&h).expect("in the pool");
            self.order.push(h);
            self.mined.insert(h, m);
        }
    }

    fn count(&self, who: &[u8; 20], pending: bool) -> u64 {
        let pooled = self.pool.values().filter(|m| m.from == *who).count();
        self.mined.values().filter(|m| m.from == *who).count() as u64 + if pending { pooled as u64 } else { 0 }
    }
}

fn leaf() -> Vec<u8> {
    let account = rlp::list(&[rlp::quantity(1), rlp::quantity(1), rlp::bytes(&[1; 32]), rlp::bytes(&keccak256(&[]))]);
    rlp::list(&[rlp::bytes(&[&[0x20u8][..], &keccak256(&[0xee; 20])].concat()), rlp::bytes(&account)])
}

impl State {
    fn block(&mut self, n: u64) -> Value {
        let word = |b: u8| Value::Str(encode(&[b; 32]));
        let q = |n: u64| Value::Str(format!("0x{n:x}"));
        let base = self.bases.iter().rev().find(|(from, _)| *from <= n).map_or(BASE_FEE, |(_, b)| *b);
        let parent = self.block_hash(n - 1);
        Value::Obj(vec![
            ("baseFeePerGas".into(), q(base)),
            ("difficulty".into(), q(0)),
            ("extraData".into(), Value::Str("0x".into())),
            ("gasLimit".into(), q(60_000_000)),
            ("gasUsed".into(), q(0)),
            ("logsBloom".into(), Value::Str(encode(&[0; 256]))),
            ("miner".into(), Value::Str(encode(&[0; 20]))),
            ("mixHash".into(), word(0)),
            ("nonce".into(), Value::Str("0x0000000000000000".into())),
            ("number".into(), q(n)),
            ("parentHash".into(), Value::Str(encode(&parent))),
            ("receiptsRoot".into(), word(1)),
            ("sha3Uncles".into(), word(2)),
            ("stateRoot".into(), Value::Str(encode(&keccak256(&leaf())))),
            ("timestamp".into(), q(time_of(n))),
            ("transactionsRoot".into(), word(3)),
        ])
    }

    fn block_hash(&mut self, n: u64) -> [u8; 32] {
        if n < FIRST {
            return keccak256(&n.to_be_bytes());
        }
        if let Some(h) = self.hashes.get(&n) {
            return *h;
        }
        for k in FIRST..n {
            if !self.hashes.contains_key(&k) {
                self.block_hash(k);
            }
        }
        let b = self.block(n);
        let h = keccak256(&zikaron_webread::proof::header_rlp(&zikaron_webread::wire::from_core(&b)).expect("a header"));
        self.hashes.insert(n, h);
        h
    }
}

fn time_of(n: u64) -> u64 {
    if n >= FIRST { BEGAN + (n - FIRST) * BLOCK_SECS } else { BEGAN - (FIRST - n) * BLOCK_SECS }
}

fn words(input: &[u8]) -> Vec<[u8; 32]> {
    input.chunks_exact(32).map(|w| w.try_into().expect("a word")).collect()
}

impl Ground {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn at(&self, secs: u64) {
        let mut s = self.state();
        s.now = s.now.max(secs);
        s.mine();
    }

    pub fn passes(&self, secs: u64) {
        let now = self.state().now;
        self.at(now + secs);
    }

    pub fn head(&self) -> u64 {
        self.state().head()
    }

    pub fn fund(&self, who: &str, wei: u128) {
        self.state().held.insert(at(who), wei);
    }

    pub fn mines(&self, on: bool) {
        let mut s = self.state();
        s.mines = on;
        s.mine();
    }

    pub fn reverts(&self, on: bool) {
        self.state().reverts = on;
    }

    pub fn base_fee(&self, wei: u64) {
        let mut s = self.state();
        let next = s.head() + 1;
        s.bases.push((next, wei));
        s.base = wei;
    }

    pub fn forgets_the_pool(&self) {
        self.state().pool.clear();
    }

    pub fn bend(&self, how: impl Fn(&Ask) -> Option<Say> + Send + 'static) {
        self.state().bend = Some(Box::new(how));
    }

    pub fn straight(&self) {
        self.state().bend = None;
    }

    pub fn code_of(&self, who: &str, code: Option<&[u8]>) {
        let mut s = self.state();
        match code {
            Some(c) => s.codes.insert(at(who), c.to_vec()),
            None => s.codes.remove(&at(who)),
        };
    }

    pub fn raws(&self) -> Vec<Vec<u8>> {
        self.state().raws.clone()
    }

    pub fn anchored(&self) -> Vec<String> {
        let s = self.state();
        s.order.iter().flat_map(|h| &s.mined[h].logs).filter(|(_, t)| t[0] == keccak256(b"Anchored(address,bytes32)")).map(|(_, t)| encode(&t[2])).collect()
    }

    fn sent_by(&self, key: &[u8; 32], to: [u8; 20], data: &[u8]) {
        let from = address_of_privkey(key).expect("a key");
        let nonce = self.state().count(&from, true);
        self.state().held.entry(from).or_insert(ETH);
        let tx = Unsigned { nonce, ..Fees::of(Some(BASE_FEE), None).with_estimate(100_000).draft(CHAIN, to, 0, data) };
        assert!(matches!(self.take(&signed(&tx, key)), Say::Ok(_)));
        self.passes(BLOCK_SECS);
    }

    pub fn anchors(&self, key: &[u8; 32], entry: &[u8], carried: bool) {
        let mut data = zikaron_web::pay::registry_calldata(&[zikaron::cryptox::sha256(entry)]);
        if carried {
            data.extend_from_slice(entry);
        }
        self.sent_by(key, self.row.registry_at(), &data);
    }

    pub fn says_it_was(&self, who: &[u8; 32]) {
        let who = address_of_privkey(who).expect("a key");
        let mut s = self.state();
        let last = *s.order.last().expect("one");
        s.mined.get_mut(&last).expect("mined").logs.iter_mut().for_each(|(_, t)| t[1] = padded(&who));
    }

    pub fn hands_over(&self, root: &[u8; 32], next: &[u8; 32]) {
        let who = address_of_privkey(root).expect("a key");
        let data = [&keccak256(b"accede(address)")[..4], &padded(&who)].concat();
        self.sent_by(next, self.row.book_at(), &data);
    }

    pub fn revokes(&self, key: &[u8; 32], entry: &[u8], grant: &[u8; 32]) {
        let data = [&keccak256(b"revoke(bytes32,bytes32)")[..4], &zikaron::cryptox::sha256(entry)[..], grant].concat();
        self.sent_by(key, self.row.revocations_at(), &data);
    }

    fn take(&self, raw: &[u8]) -> Say {
        let mut s = self.state();
        let hash = keccak256(raw);
        s.raws.push(raw.to_vec());
        if s.pool.contains_key(&hash) || s.mined.contains_key(&hash) {
            return Say::Err(-32000, "already known".into());
        }
        let Some((tx, from)) = Unsigned::of_raw(raw) else { return Say::Err(-32602, "rlp: not a transaction".into()) };
        assert_eq!(tx.chain_id, CHAIN, "victim: one whose transaction another chain takes too");
        let (mined, pooled) = (s.count(&from, false), s.count(&from, true));
        if tx.nonce < mined {
            return Say::Err(-32000, "nonce too low".into());
        }
        if tx.nonce < pooled {
            return Say::Err(-32000, "replacement transaction underpriced".into());
        }
        let cost = u128::from(tx.max_fee) * u128::from(tx.gas) + tx.value;
        if s.held.get(&from).copied().unwrap_or(0) < cost {
            return Say::Err(-32000, "insufficient funds for gas * price + value".into());
        }
        if tx.max_fee < s.base {
            return Say::Err(-32000, "max fee per gas less than block base fee".into());
        }
        let block = s.head() + 1;
        let mut logs: Vec<([u8; 20], Vec<[u8; 32]>)> = Vec::new();
        let anchor = keccak256(b"Anchored(address,bytes32)");
        if tx.to == self.row.registry_at() && tx.data.len() >= 36 {
            let hashes = if tx.data[..4] == keccak256(b"anchor(bytes32)")[..4] { words(&tx.data[4..36]) } else { words(&tx.data[4..])[2..].to_vec() };
            logs.extend(hashes.into_iter().map(|h| (tx.to, vec![anchor, padded(&from), h])));
        }
        if tx.to == self.row.book_at() && tx.data[..4] == keccak256(b"accede(address)")[..4] {
            let root: [u8; 20] = tx.data[16..36].try_into().expect("an address");
            s.current.insert(root, from);
            logs.push((tx.to, vec![keccak256(b"Acceded(address,address,address)"), padded(&root), padded(&from), padded(&root)]));
        }
        if tx.to == self.row.revocations_at() && tx.data[..4] == keccak256(b"revoke(bytes32,bytes32)")[..4] {
            let given = words(&tx.data[4..]);
            logs.push((tx.to, vec![anchor, padded(&from), given[0]]));
            logs.push((tx.to, vec![keccak256(b"Revoked(address,bytes32)"), padded(&from), given[1]]));
        }
        let status = u64::from(!s.reverts);
        if status == 0 {
            logs.clear();
        }
        let fields = rlp::decode_all(&raw[1..]).expect("a list");
        let cell = |i: usize| {
            let hex = encode(fields.list().expect("cells")[i].bytes().expect("bytes")).trim_start_matches("0x").trim_start_matches('0').to_string();
            Value::Str(format!("0x{}", if hex.is_empty() { "0".into() } else { hex }))
        };
        let q = |n: u64| Value::Str(format!("0x{n:x}"));
        let in_block = s.block_hash(block);
        let t = Value::Obj(vec![
            ("accessList".into(), Value::Arr(Vec::new())),
            ("blockHash".into(), Value::Str(encode(&in_block))),
            ("blockNumber".into(), q(block)),
            ("chainId".into(), q(tx.chain_id)),
            ("from".into(), Value::Str(encode(&from))),
            ("gas".into(), q(tx.gas)),
            ("hash".into(), Value::Str(encode(&hash))),
            ("input".into(), Value::Str(encode(&tx.data))),
            ("maxFeePerGas".into(), q(tx.max_fee)),
            ("maxPriorityFeePerGas".into(), q(tx.max_priority_fee)),
            ("nonce".into(), q(tx.nonce)),
            ("r".into(), cell(10)),
            ("s".into(), cell(11)),
            ("to".into(), Value::Str(encode(&tx.to))),
            ("transactionIndex".into(), q(0)),
            ("type".into(), Value::Str("0x2".into())),
            ("v".into(), cell(9)),
            ("value".into(), Value::Str(format!("0x{:x}", tx.value))),
            ("yParity".into(), cell(9)),
        ]);
        if let Some(h) = s.held.get_mut(&from) {
            *h -= tx.value + u128::from(tx.gas / 2) * u128::from(BASE_FEE);
        }
        s.pool.insert(hash, Mined { block, from, tx: t, status, logs });
        Say::Ok(format!("\"{}\"", encode(&hash)))
    }

    fn logs(&self, f: &Value) -> String {
        let mut s = self.state();
        let blocks: Vec<u64> = s.mined.values().map(|m| m.block).collect();
        for b in blocks {
            s.block_hash(b);
        }
        let num = |k: &str| f.member(k).and_then(Value::as_str).and_then(|x| u64::from_str_radix(x.trim_start_matches("0x"), 16).ok()).unwrap_or(0);
        let texts = |v: &Value| -> Vec<String> {
            match v {
                Value::Str(x) => vec![x.to_ascii_lowercase()],
                Value::Arr(a) => a.iter().filter_map(Value::as_str).map(str::to_ascii_lowercase).collect(),
                _ => Vec::new(),
            }
        };
        let of: Vec<String> = f.member("address").map(texts).unwrap_or_default();
        let topics: Vec<Vec<String>> = f.member("topics").and_then(Value::as_arr).map(|t| t.iter().map(texts).collect()).unwrap_or_default();
        let mut out: Vec<String> = Vec::new();
        let mut mined: Vec<(&[u8; 32], &Mined)> = s.order.iter().map(|h| (h, &s.mined[h])).filter(|(_, m)| (num("fromBlock")..=num("toBlock")).contains(&m.block)).collect();
        mined.sort_by_key(|(_, m)| m.block);
        for (h, m) in mined {
            let place = s.order.iter().filter(|x| s.mined[*x].block == m.block).position(|x| x == h).unwrap_or(0);
            for (i, (from, ts)) in m.logs.iter().enumerate() {
                let ts: Vec<String> = ts.iter().map(|t| encode(t)).collect();
                if !of.contains(&encode(from)) || !topics.iter().enumerate().all(|(i, want)| want.is_empty() || ts.get(i).is_some_and(|t| want.contains(t))) {
                    continue;
                }
                out.push(format!(
                    r#"{{"address":"{}","blockHash":"{}","blockNumber":"0x{:x}","data":"0x","logIndex":"0x{:x}","removed":false,"topics":[{}],"transactionHash":"{}","transactionIndex":"0x{place:x}"}}"#,
                    encode(from),
                    encode(&s.hashes[&m.block]),
                    m.block,
                    place * 16 + i,
                    ts.iter().map(|t| format!("\"{t}\"")).collect::<Vec<_>>().join(","),
                    encode(h)
                ));
            }
        }
        format!("[{}]", out.join(","))
    }

    fn told(&self, method: &str, params: &Value) -> Say {
        let p = params.as_arr().cloned().unwrap_or_default();
        let one = |i: usize| p.get(i).and_then(Value::as_str).unwrap_or_default().to_string();
        let who = || decode(&one(0)).and_then(|b| <[u8; 20]>::try_from(b).ok()).unwrap_or_default();
        let hash = || decode(&one(0)).and_then(|b| <[u8; 32]>::try_from(b).ok()).unwrap_or_default();
        let number = |x: &str| u64::from_str_radix(x.trim_start_matches("0x"), 16).ok();
        if method == "eth_sendRawTransaction" {
            return self.take(&decode(&one(0)).unwrap_or_default());
        }
        if method == "eth_getLogs" {
            return Say::Ok(self.logs(&p[0]));
        }
        let mut s = self.state();
        let head = s.head();
        let text = |v: &Value| String::from_utf8(zikaron::json::canon_bytes(v)).expect("text");
        Say::Ok(match method {
            "eth_chainId" => qty(CHAIN),
            "eth_blockNumber" => qty(head),
            "eth_getBlockByNumber" => {
                let n = number(&one(0)).unwrap_or(head);
                if n > head {
                    return Say::Ok("null".into());
                }
                let Value::Obj(mut b) = s.block(n) else { unreachable!() };
                b.push(("hash".into(), Value::Str(encode(&s.block_hash(n)))));
                text(&Value::Obj(b))
            }
            "eth_getBlockByHash" => {
                let n = s.hashes.iter().find(|(_, h)| **h == hash()).map(|(n, _)| *n);
                n.map_or("null".into(), |n| text(&s.block(n)))
            }
            "eth_getProof" => format!(r#"{{"accountProof":["{}"],"address":"{}"}}"#, encode(&leaf()), one(0)),
            "eth_feeHistory" => r#"{"oldestBlock":"0x1","reward":[["0x3b9aca00"],["0x3b9aca00"]]}"#.into(),
            "eth_getBalance" => qty(s.held.get(&who()).copied().unwrap_or(0)),
            "eth_getTransactionCount" => qty(s.count(&who(), one(1) == "pending")),
            "eth_estimateGas" => {
                let data = p[0].member("data").and_then(Value::as_str).map_or(0, |d| d.len() as u64 / 2);
                qty(45_000 + 16 * data)
            }
            "eth_getCode" => format!("\"{}\"", encode(s.codes.get(&who()).map_or(&[][..], Vec::as_slice))),
            "eth_call" => {
                let data = p[0].member("data").and_then(Value::as_str).and_then(decode).unwrap_or_default();
                let of: [u8; 20] = data[16..36].try_into().expect("an address");
                let sel = &data[..4];
                let now = s.current.get(&of).copied().unwrap_or(of);
                let root = s.current.iter().find(|(_, k)| **k == of).map_or(of, |(r, _)| *r);
                format!("\"{}\"", encode(&padded(&if sel == &keccak256(b"current(address)")[..4] { now } else { root })))
            }
            "eth_getTransactionByHash" => match (s.mined.get(&hash()), s.pool.get(&hash())) {
                (Some(m), _) => String::from_utf8(zikaron::json::canon_bytes(&m.tx)).expect("text"),
                (None, Some(m)) => {
                    let Value::Obj(mut t) = m.tx.clone() else { unreachable!() };
                    t.iter_mut().filter(|(k, _)| ["blockHash", "blockNumber", "transactionIndex"].contains(&k.as_str())).for_each(|(_, v)| *v = Value::Null);
                    String::from_utf8(zikaron::json::canon_bytes(&Value::Obj(t))).expect("text")
                }
                _ => "null".into(),
            },
            "eth_getTransactionReceipt" => {
                let m = s.mined.get(&hash()).map(|m| (m.block, m.status));
                m.map_or("null".into(), |(block, status)| format!(r#"{{"blockHash":"{}","blockNumber":"0x{block:x}","logs":[],"status":"0x{status:x}","transactionHash":"{}"}}"#, encode(&s.block_hash(block)), encode(&hash())))
            }
            other => return Say::Err(-32601, format!("method not found {other}")),
        })
    }

    pub fn says(&self, node: usize, method: &str, params: &Value) -> Say {
        let said = self.told(method, params);
        let s = self.state();
        s.bend.as_ref().and_then(|b| b(&Ask { node, method, params, said: &said })).unwrap_or(said)
    }

    pub fn came(&self, node: usize, method: &str, params: &Value, ticket: u64) -> Came {
        let body = |inner: String| Came::Answer { status: 200, body: format!(r#"{{"id":{ticket},"jsonrpc":"2.0",{inner}}}"#).into_bytes() };
        match self.says(node, method, params) {
            Say::Ok(v) => body(format!("\"result\":{v}")),
            Say::Err(code, m) => body(format!(r#""error":{{"code":{code},"message":"{m}"}}"#)),
            Say::Cut => Came::Cut("refused".into()),
        }
    }
}
