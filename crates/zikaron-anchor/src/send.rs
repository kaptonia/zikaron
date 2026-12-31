use crate::rlp;
use crate::rpc::{Broke, Endpoint, Trouble};
use crate::tx;
use zikaron::cryptox;
use zikaron::hexfmt;
use zikaron::json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Registry,
}

pub const PRIORITY_FEE: u64 = 1_000_000_000;
pub const MAX_FEE: u64 = 3_000_000_000;
pub const GAS_LIMIT: u64 = 200_000;

pub const GAS_MAX: u64 = u64::MAX / 3 * 2;

pub fn limit_for(estimate: u64) -> u64 {
    u64::try_from((estimate as u128 * 3).div_ceil(2)).unwrap_or(u64::MAX)
}
#[derive(Clone, Debug, PartialEq)]
pub enum NoGas<E> {
    Network(E),
    Refused(E),
    NotText(Value),
    Unreadable(String),
    OverCap(u128),
}

pub fn estimate_within(limit: u64) -> u64 {
    u64::try_from(limit as u128 * 2 / 3).unwrap_or(u64::MAX)
}

pub fn estimate_call(from: &[u8; 20], to: &[u8; 20], data: &[u8]) -> Value {
    Value::Obj(vec![
        ("data".into(), Value::Str(hexfmt::encode(data))),
        ("from".into(), Value::Str(hexfmt::encode(from))),
        ("to".into(), Value::Str(hexfmt::encode(to))),
    ])
}

pub fn estimate_gas<E>(
    head: impl FnOnce() -> Result<u64, E>,
    ask: impl FnOnce(&Value) -> Result<Value, E>,
    call: Value,
    is_network: impl Fn(&E) -> bool,
) -> Result<u64, NoGas<E>> {
    crate::seam();
    let v = head()
        .and_then(|height| ask(&Value::Arr(vec![call, Value::Str(format!("0x{height:x}"))])))
        .map_err(|e| if is_network(&e) { NoGas::Network(e) } else { NoGas::Refused(e) })?;
    let hex = match &v {
        Value::Str(s) => s.clone(),
        other => return Err(NoGas::NotText(other.clone())),
    };
    let n = quantity_128(&hex).ok_or_else(|| NoGas::Unreadable(hex.clone()))?;
    if n > GAS_MAX as u128 {
        return Err(NoGas::OverCap(n));
    }
    Ok(n as u64)
}

fn quantity_128(x: &str) -> Option<u128> {
    let body = x.strip_prefix("0x")?;
    if body.is_empty() || body.len() > 32 || !body.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u128::from_str_radix(body, 16).ok()
}

pub const REPLACE_BUMP_PERCENT: u64 = 10;

pub const TIP_BLOCKS: u64 = 20;
pub const TIP_PERCENTILE: u64 = 50;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fees {
    pub max_fee: u64,
    pub priority: u64,
    pub gas_limit: u64,
    pub from_chain: bool,
    pub data: u128,
}

impl Fees {
    pub fn fallback() -> Fees {
        Fees { max_fee: MAX_FEE, priority: PRIORITY_FEE, gas_limit: GAS_LIMIT, from_chain: false, data: 0 }
    }

    pub fn of(base_fee: Option<u64>, tip: Option<u64>) -> Fees {
        let Some(base) = base_fee else { return Fees::fallback() };
        let priority = tip.map(|t| t.min(PRIORITY_FEE)).unwrap_or(PRIORITY_FEE);
        Fees { max_fee: base.saturating_mul(2).saturating_add(priority), priority, gas_limit: GAS_LIMIT, from_chain: true, data: 0 }
    }

    pub fn replacing(old: Fees, now: Fees) -> Fees {
        let up = |x: u64| x.saturating_mul(100 + REPLACE_BUMP_PERCENT).div_ceil(100).max(x.saturating_add(1));
        let max_fee = now.max_fee.max(up(old.max_fee));
        let priority = now.priority.max(up(old.priority)).min(max_fee);
        Fees { max_fee, priority, gas_limit: old.gas_limit, from_chain: now.from_chain, data: now.data }
    }

    pub fn higher(self, other: Fees) -> Fees {
        Fees { max_fee: self.max_fee.max(other.max_fee), priority: self.priority.max(other.priority), ..self }
    }

    pub fn emptying(self) -> Fees {
        Fees { data: self.data.saturating_mul(DATA_FEE_ROOM), ..self }
    }

    pub fn of_raw(raw: &[u8]) -> Option<Fees> {
        let (2, list) = (*raw.first()?, rlp::decode_all(&raw[1..])?) else { return None };
        let cell = |i: usize| list.list()?.get(i)?.u64();
        Some(Fees { priority: cell(2)?, max_fee: cell(3)?, gas_limit: cell(4)?, from_chain: true, data: 0 })
    }

    pub fn with_estimate(self, estimate: u64) -> Fees {
        Fees { gas_limit: limit_for(estimate), ..self }
    }

    pub fn with_data(self, data: u128) -> Fees {
        Fees { data, ..self }
    }

    pub fn at_gas(self, gas: u64) -> u128 {
        (self.max_fee as u128 * gas as u128).saturating_add(self.data)
    }

    pub fn cap_wei(self) -> u128 {
        self.at_gas(self.gas_limit)
    }

    pub fn draft(self, chain_id: u64, to: [u8; 20], value: u128, data: &[u8]) -> Unsigned {
        Unsigned { chain_id, nonce: u64::MAX, max_priority_fee: self.priority, max_fee: self.max_fee, gas: self.gas_limit, to, value, data: data.to_vec() }
    }
}

pub fn value_of_raw(raw: &[u8]) -> Option<u128> {
    let list = rlp::decode_all(raw.get(1..)?)?;
    let b = list.list()?.get(6)?.bytes()?.to_vec();
    (b.len() <= 16).then(|| b.iter().fold(0u128, |n, x| (n << 8) | u128::from(*x)))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Again {
    Same(Fees),
    Anew(Fees),
}

pub fn again(old: Fees, base: Option<u64>, estimate: Option<u64>, now: Fees) -> Again {
    match (base, estimate) {
        (Some(base), Some(estimate)) if old.max_fee < base || old.gas_limit < estimate => Again::Anew(Fees { gas_limit: old.gas_limit.max(now.gas_limit), ..Fees::replacing(old, now) }),
        _ => Again::Same(Fees { data: now.data, ..old }),
    }
}

pub const DATA_FEE_ROOM: u128 = 2;

pub const DATA_FEE_ORACLE: [u8; 20] = [0x42, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x0f];

pub fn data_fee<T>(tx: &Unsigned, ask: &mut dyn FnMut(&str, &Value) -> Result<Value, T>, shape: &dyn Fn(&str, &Value) -> T) -> Result<u128, T> {
    let at = zikaron::hexfmt::encode(&DATA_FEE_ORACLE);
    let code = ask("eth_getCode", &Value::Arr(vec![Value::Str(at), Value::Str("latest".into())]))?;
    let code = code.as_str().and_then(zikaron::hexfmt::decode).ok_or_else(|| shape("eth_getCode", &code))?;
    if code.is_empty() {
        return Ok(0);
    }
    let bytes = tx.payload();
    let word = |n: usize| {
        let mut w = [0u8; 32];
        w[24..].copy_from_slice(&(n as u64).to_be_bytes());
        w
    };
    let mut data = zikaron::cryptox::keccak256(b"getL1Fee(bytes)")[..4].to_vec();
    data.extend_from_slice(&word(32));
    data.extend_from_slice(&word(bytes.len()));
    data.extend_from_slice(&bytes);
    data.resize(4 + 64 + bytes.len().div_ceil(32) * 32, 0);
    let fee = ask("eth_call", &crate::book::call_params(&DATA_FEE_ORACLE, &data, "latest"))?;
    let answered = fee.as_str().and_then(zikaron::hexfmt::decode).filter(|w| w.len() == 32 && w[..16].iter().all(|b| *b == 0));
    answered.map(|w| u128::from_be_bytes(w[16..].try_into().unwrap_or([0; 16]))).ok_or_else(|| shape("eth_call", &fee))
}

pub fn tip_params(block: u64) -> Value {
    Value::Arr(vec![
        Value::Str(format!("0x{TIP_BLOCKS:x}")),
        Value::Str(format!("0x{block:x}")),
        Value::Arr(vec![Value::Int(TIP_PERCENTILE)]),
    ])
}

pub fn tip_of(history: &Value) -> Option<u64> {
    let Some(Value::Arr(blocks)) = history.member("reward") else { return None };
    let mut tips: Vec<u64> = Vec::with_capacity(blocks.len());
    for b in blocks {
        let Value::Arr(cells) = b else { return None };
        let [Value::Str(one)] = cells.as_slice() else { return None };
        tips.push(quantity(one)?);
    }
    if tips.is_empty() {
        return None;
    }
    let paid: Vec<u64> = tips.iter().copied().filter(|t| *t != 0).collect();
    let mut over = if paid.is_empty() { tips } else { paid };
    over.sort_unstable();
    Some(over[(over.len() - 1) / 2])
}

pub fn base_fee_of(block: &Value) -> Option<u64> {
    let body = block.member("baseFeePerGas")?.as_str()?.strip_prefix("0x")?;
    if body.is_empty() || body.len() > 32 || !body.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u128::from_str_radix(body, 16).ok().and_then(|n| u64::try_from(n).ok())
}

pub fn read_fees(ep: &mut dyn Endpoint) -> Fees {
    read_price(ep).1
}

fn read_price(ep: &mut dyn Endpoint) -> (Option<u64>, Fees) {
    crate::seam();
    let mut ask = |method: &str, params: &Value| crate::patience::ask(ep, method, params).ok().and_then(|w| crate::judge::read_as_decided(method, params, &w));
    let Some(head) = ask("eth_blockNumber", &Value::Arr(vec![])).as_ref().and_then(|v| v.as_str().and_then(quantity)) else {
        return (None, Fees::fallback());
    };
    let block = Value::Arr(vec![Value::Str(format!("0x{head:x}")), Value::Bool(false)]);
    let base = ask("eth_getBlockByNumber", &block).and_then(|b| base_fee_of(&b));
    let tip = ask("eth_feeHistory", &tip_params(head)).and_then(|h| tip_of(&h));
    (base, Fees::of(base, tip))
}

pub fn read_head(ep: &mut dyn Endpoint) -> Option<u64> {
    head_of(ep).ok()
}

pub fn head_of(ep: &mut dyn Endpoint) -> Result<u64, Trouble> {
    crate::seam();
    let params = Value::Arr(vec![]);
    let w = crate::patience::ask(ep, "eth_blockNumber", &params)?;
    crate::judge::read_as_decided("eth_blockNumber", &params, &w)
        .as_ref()
        .and_then(|v| v.as_str().and_then(quantity))
        .ok_or_else(|| Trouble::Transport(Broke::Unread { method: "eth_blockNumber".into() }))
}

pub(crate) fn quantity(x: &str) -> Option<u64> {
    let body = x.strip_prefix("0x")?;
    if body.is_empty() || body.len() > 16 || !body.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u64::from_str_radix(body, 16).ok()
}

pub fn fee_cap_wei() -> u128 {
    Fees::fallback().cap_wei()
}

pub fn selector_anchor() -> [u8; 4] {
    selector("anchor(bytes32)")
}

pub fn selector_anchor_many() -> [u8; 4] {
    selector("anchorMany(bytes32[])")
}

fn selector(sig: &str) -> [u8; 4] {
    let h = cryptox::keccak256(sig.as_bytes());
    [h[0], h[1], h[2], h[3]]
}

pub fn registry_calldata(hashes: &[[u8; 32]]) -> Vec<u8> {
    if hashes.len() == 1 {
        let mut out = selector_anchor().to_vec();
        out.extend_from_slice(&hashes[0]);
        return out;
    }
    let mut out = selector_anchor_many().to_vec();
    let mut head = [0u8; 32];
    head[24..].copy_from_slice(&32u64.to_be_bytes());
    out.extend_from_slice(&head);
    let mut len = [0u8; 32];
    len[24..].copy_from_slice(&(hashes.len() as u64).to_be_bytes());
    out.extend_from_slice(&len);
    for h in hashes {
        out.extend_from_slice(h);
    }
    out
}

pub fn carried_calldata(entry: &[u8]) -> Vec<u8> {
    let mut out = registry_calldata(&[cryptox::sha256(entry)]);
    out.extend_from_slice(entry);
    out
}

pub struct Unsigned {
    pub chain_id: u64,
    pub nonce: u64,
    pub max_priority_fee: u64,
    pub max_fee: u64,
    pub gas: u64,
    pub to: [u8; 20],
    pub value: u128,
    pub data: Vec<u8>,
}

impl Unsigned {
    fn fields(&self) -> Vec<Vec<u8>> {
        vec![
            rlp::quantity(self.chain_id),
            rlp::quantity(self.nonce),
            rlp::quantity(self.max_priority_fee),
            rlp::quantity(self.max_fee),
            rlp::quantity(self.gas),
            rlp::bytes(&self.to),
            rlp::scalar(&self.value.to_be_bytes()),
            rlp::bytes(&self.data),
            rlp::list(&[]),
        ]
    }

    pub fn payload(&self) -> Vec<u8> {
        let mut p = vec![2u8];
        p.extend_from_slice(&rlp::list(&self.fields()));
        p
    }

    pub fn of_raw(raw: &[u8]) -> Option<(Unsigned, [u8; 20])> {
        let (2, list) = (*raw.first()?, rlp::decode_all(&raw[1..])?) else { return None };
        let cells = list.list()?;
        let n = |i: usize| cells.get(i)?.u64();
        let word = |i: usize| -> Option<[u8; 32]> {
            let b = cells.get(i)?.bytes()?;
            let mut w = [0u8; 32];
            w.get_mut(32usize.checked_sub(b.len())?..)?.copy_from_slice(b);
            Some(w)
        };
        let tx = Unsigned {
            chain_id: n(0)?,
            nonce: n(1)?,
            max_priority_fee: n(2)?,
            max_fee: n(3)?,
            gas: n(4)?,
            to: cells.get(5)?.bytes()?.try_into().ok()?,
            value: value_of_raw(raw)?,
            data: cells.get(7)?.bytes()?.to_vec(),
        };
        let from = cryptox::recover_address(&cryptox::keccak256(&tx.payload()), &word(10)?, &word(11)?, u8::try_from(n(9)?).ok()?)?;
        Some((tx, from))
    }

    pub fn sign(&self, key: &[u8; 32]) -> Option<(Vec<u8>, [u8; 32])> {
        let digest = cryptox::keccak256(&self.payload());
        let (r, s, v) = cryptox::sign_digest(key, &digest)?;
        let y = v.checked_sub(27)?;
        let mut full = self.fields();
        full.push(rlp::scalar(&[y]));
        full.push(rlp::scalar(&r));
        full.push(rlp::scalar(&s));
        let mut raw = vec![2u8];
        raw.extend_from_slice(&rlp::list(&full));
        let hash = cryptox::keccak256(&raw);
        Some((raw, hash))
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Confirm {
    Included { status: u64, block_number: u64 },
    NotYet,
    Unreachable(String),
    Split { has: Vec<String>, not_yet: Vec<String> },
}

pub struct Sent {
    pub tx: [u8; 32],
    pub form: Form,
    pub confirm: Confirm,
}

impl Sent {
    pub fn anchored(&self) -> bool {
        matches!(self.confirm, Confirm::Included { status: 1, .. })
    }
}

pub fn anchor(
    ep: &mut dyn Endpoint,
    key: &[u8; 32],
    chain_id: u64,
    form: Form,
    registry: Option<[u8; 20]>,
    hashes: &[[u8; 32]],
    calldata_override: Option<Vec<u8>>,
    wait: std::time::Duration,
) -> Result<Sent, Trouble> {
    crate::seam();
    let fees = read_fees(ep);
    let hash = broadcast(ep, key, chain_id, form, registry, hashes, calldata_override, fees)?;
    let confirm = confirm(ep, &hash, wait);
    Ok(Sent { tx: hash, form, confirm })
}

#[derive(Debug)]
pub enum NotSent {
    Gas(NoGas<Trouble>),
    Send(Trouble),
    Nonce(Option<Value>),
    Land(String),
    Funds,
    Broadcast([u8; 32], Trouble),
}

#[allow(clippy::too_many_arguments)]
pub fn anchor_estimated(
    ep: &mut dyn Endpoint,
    key: &[u8; 32],
    chain_id: u64,
    form: Form,
    registry: Option<[u8; 20]>,
    hashes: &[[u8; 32]],
    calldata_override: Option<Vec<u8>>,
    wait: std::time::Duration,
) -> Result<(Sent, u64), NotSent> {
    anchor_landed(ep, key, chain_id, form, registry, hashes, calldata_override, wait, None, &mut |_, _| Ok(()), &mut |_, _, _| Ok(()))
}

#[derive(Clone, Copy, Debug)]
pub enum At<'a> {
    Next,
    Nonce(u64),
    Again { nonce: u64, raw: &'a [u8] },
}

#[allow(clippy::too_many_arguments)]
pub fn anchor_landed(
    ep: &mut dyn Endpoint,
    key: &[u8; 32],
    chain_id: u64,
    form: Form,
    registry: Option<[u8; 20]>,
    hashes: &[[u8; 32]],
    calldata_override: Option<Vec<u8>>,
    wait: std::time::Duration,
    nonce: Option<u64>,
    land: &mut dyn FnMut(u64, &[u8; 32]) -> Result<(), String>,
    funds: &mut dyn FnMut(&mut dyn Endpoint, u128, &[u8; 20]) -> Result<(), ()>,
) -> Result<(Sent, u64), NotSent> {
    anchor_at(ep, key, chain_id, form, registry, hashes, calldata_override, wait, nonce.map_or(At::Next, At::Nonce), &mut |n, h, _| land(n, h), funds)
}

#[allow(clippy::too_many_arguments)]
pub fn anchor_at(
    ep: &mut dyn Endpoint,
    key: &[u8; 32],
    chain_id: u64,
    form: Form,
    registry: Option<[u8; 20]>,
    hashes: &[[u8; 32]],
    calldata_override: Option<Vec<u8>>,
    wait: std::time::Duration,
    at: At,
    land: &mut dyn FnMut(u64, &[u8; 32], &[u8]) -> Result<(), String>,
    funds: &mut dyn FnMut(&mut dyn Endpoint, u128, &[u8; 20]) -> Result<(), ()>,
) -> Result<(Sent, u64), NotSent> {
    crate::seam();
    let (base, fees) = read_price(ep);
    let from = cryptox::address_of_privkey(key).ok_or(NotSent::Send(Trouble::Transport(Broke::KeyRange)))?;
    let (to, data) = target(form, registry, hashes, calldata_override.clone(), from).map_err(NotSent::Send)?;
    let call = estimate_call(&from, &to, &data);
    let mut ask = |method: &str, params: &Value| -> Result<Value, Trouble> {
        let w = crate::patience::ask(ep, method, params)?;
        crate::judge::read_as_decided(method, params, &w).ok_or_else(|| Trouble::Transport(Broke::Unread { method: method.to_string() }))
    };
    let gas = {
        let head = match ask("eth_blockNumber", &Value::Arr(vec![])) {
            Ok(v) => v.as_str().and_then(quantity).ok_or_else(|| Trouble::Transport(Broke::Unread { method: "eth_blockNumber".into() })),
            Err(Trouble::Node(m)) => Err(Trouble::Transport(Broke::Said(m))),
            Err(t) => Err(t),
        };
        estimate_gas(|| head, |params| ask("eth_estimateGas", params), call, |t| !crate::said::refuses_the_call(t))
    };
    let before = match at {
        At::Again { raw, .. } => Fees::of_raw(raw).map(|old| (raw, old)),
        _ => None,
    };
    let (gas, fees) = match (gas, before) {
        (Err(NoGas::Network(_) | NoGas::NotText(_) | NoGas::Unreadable(_)), Some((_, old))) => (None, old),
        (Err(no), _) => return Err(NotSent::Gas(no)),
        (Ok(gas), _) => (Some(gas), fees.with_estimate(gas)),
    };
    let shape = |method: &str, _: &Value| Trouble::Transport(Broke::Unread { method: method.to_string() });
    let fees = fees.with_data(data_fee(&fees.draft(chain_id, to, 0, &data), &mut ask, &shape).map_err(NotSent::Send)?);
    let fees = match before.map(|(raw, old)| (raw, again(old, base, gas, fees))) {
        Some((raw, Again::Same(old))) => {
            funds(&mut *ep, old.cap_wei(), &from).map_err(|_| NotSent::Funds)?;
            let hash = cryptox::keccak256(raw);
            held_or(submit(ep, raw, &hash)).map_err(|t| NotSent::Broadcast(hash, t))?;
            let confirm = confirm(ep, &hash, wait);
            return Ok((Sent { tx: hash, form, confirm }, old.gas_limit));
        }
        Some((_, Again::Anew(raised))) => raised,
        None => fees,
    };
    funds(&mut *ep, fees.cap_wei(), &from).map_err(|_| NotSent::Funds)?;
    let nonce = match at {
        At::Nonce(n) | At::Again { nonce: n, .. } => n,
        At::Next => {
            let v = next_nonce(ep, &from).map_err(NotSent::Send)?;
            tx::hex_qty(&v).ok_or_else(|| NotSent::Nonce(crate::wire::to_core(&v)))?
        }
    };
    let (raw, hash) = sign_at(key, chain_id, form, registry, hashes, calldata_override, fees, nonce).map_err(NotSent::Send)?;
    land(nonce, &hash, &raw).map_err(NotSent::Land)?;
    submit(ep, &raw, &hash).map_err(|t| NotSent::Broadcast(hash, t))?;
    let confirm = confirm(ep, &hash, wait);
    Ok((Sent { tx: hash, form, confirm }, fees.gas_limit))
}

pub fn held_or(sent: Result<(), Trouble>) -> Result<(), Trouble> {
    match sent {
        Err(t) if crate::said::already_held(&t) => Ok(()),
        other => other,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unheld {
    Void,
    Unused,
    Wait,
}

pub fn unheld(on_chain: Option<u64>, mine: u64, none_included: impl FnOnce() -> bool) -> Unheld {
    match on_chain {
        None => Unheld::Wait,
        Some(n) if n > mine => match none_included() {
            true => Unheld::Void,
            false => Unheld::Wait,
        },
        Some(_) => Unheld::Unused,
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Earlier {
    Included { tx: [u8; 32], status: u64, block_number: u64 },
    Held { tx: [u8; 32] },
    Void,
    Unused { nonce: u64 },
    Unread { tx: [u8; 32], said: String },
}

pub fn earlier(ep: &mut dyn Endpoint, from: &[u8; 20], sent: &[(u64, [u8; 32])]) -> Earlier {
    crate::seam();
    let last = sent.last().map(|(_, h)| *h).unwrap_or([0u8; 32]);
    let unread = |said: String| Earlier::Unread { tx: last, said };
    let by_hash = |h: &[u8; 32]| Value::Arr(vec![Value::Str(hexfmt::encode(h))]);
    let receipt = |ep: &mut dyn Endpoint, h: &[u8; 32]| -> Result<Option<(u64, u64)>, String> {
        let w = crate::patience::ask(ep, "eth_getTransactionReceipt", &by_hash(h)).map_err(|t| format!("eth_getTransactionReceipt {t:?}"))?;
        if w.is_null() {
            return Ok(None);
        }
        match (tx::qty_u64(&w, "status"), tx::qty_u64(&w, "blockNumber")) {
            (Some(s), Some(b)) => Ok(Some((s, b))),
            _ => Err(Broke::Unread { method: "eth_getTransactionReceipt".into() }.evidence()),
        }
    };
    for (_, h) in sent {
        match receipt(ep, h) {
            Ok(Some((status, block_number))) => return Earlier::Included { tx: *h, status, block_number },
            Ok(None) => {}
            Err(said) => return unread(said),
        }
    }
    for (_, h) in sent {
        match crate::patience::ask(ep, "eth_getTransactionByHash", &by_hash(h)) {
            Ok(w) if w.is_null() => {}
            Ok(w) if w.member("hash").is_some() => return Earlier::Held { tx: *h },
            Ok(w) => return unread(format!("eth_getTransactionByHash {}", crate::wire::write(&w))),
            Err(t) => return unread(format!("eth_getTransactionByHash {t:?}")),
        }
    }
    let latest = Value::Arr(vec![Value::Str(hexfmt::encode(from)), Value::Str("latest".into())]);
    let on_chain = match crate::patience::ask(ep, "eth_getTransactionCount", &latest) {
        Ok(w) => match tx::hex_qty(&w) {
            Some(n) => n,
            None => return unread(format!("eth_getTransactionCount {}", crate::wire::write(&w))),
        },
        Err(t) => return unread(format!("eth_getTransactionCount {t:?}")),
    };
    let mine = sent.iter().map(|(n, _)| *n).max().unwrap_or(0);
    let mut heard: Option<Earlier> = None;
    let judged = unheld(Some(on_chain), mine, || {
        for (_, h) in sent {
            match receipt(ep, h) {
                Ok(None) => {}
                Ok(Some((status, block_number))) => {
                    heard = Some(Earlier::Included { tx: *h, status, block_number });
                    return false;
                }
                Err(said) => {
                    heard = Some(unread(said));
                    return false;
                }
            }
        }
        true
    });
    match judged {
        Unheld::Void => Earlier::Void,
        Unheld::Unused => Earlier::Unused { nonce: mine },
        Unheld::Wait => heard.unwrap_or_else(|| unread("eth_getTransactionCount".into())),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn broadcast(
    ep: &mut dyn Endpoint,
    key: &[u8; 32],
    chain_id: u64,
    form: Form,
    registry: Option<[u8; 20]>,
    hashes: &[[u8; 32]],
    calldata_override: Option<Vec<u8>>,
    fees: Fees,
) -> Result<[u8; 32], Trouble> {
    crate::seam();
    let (raw, hash) = sign_for(ep, key, chain_id, form, registry, hashes, calldata_override, fees)?;
    submit(ep, &raw, &hash)?;
    Ok(hash)
}

#[allow(clippy::too_many_arguments)]
pub fn sign_for(
    ep: &mut dyn Endpoint,
    key: &[u8; 32],
    chain_id: u64,
    form: Form,
    registry: Option<[u8; 20]>,
    hashes: &[[u8; 32]],
    calldata_override: Option<Vec<u8>>,
    fees: Fees,
) -> Result<(Vec<u8>, [u8; 32]), Trouble> {
    crate::seam();
    let from = cryptox::address_of_privkey(key).ok_or(Trouble::Transport(Broke::KeyRange))?;
    let v = next_nonce(ep, &from)?;
    let nonce = tx::hex_qty(&v).ok_or(Trouble::Transport(Broke::Unread { method: "eth_getTransactionCount".into() }))?;
    sign_at(key, chain_id, form, registry, hashes, calldata_override, fees, nonce)
}

fn next_nonce(ep: &mut dyn Endpoint, from: &[u8; 20]) -> Result<crate::wire::W, Trouble> {
    match ep.picked_nonce(from) {
        Some(n) => Ok(crate::wire::from_core(&Value::Str(format!("0x{n:x}")))),
        None => crate::patience::ask(ep, "eth_getTransactionCount", &nonce_params(from)),
    }
}

pub fn nonce_params(from: &[u8; 20]) -> Value {
    Value::Arr(vec![Value::Str(hexfmt::encode(from)), Value::Str("pending".into())])
}

#[allow(clippy::too_many_arguments)]
pub fn sign_at(
    key: &[u8; 32],
    chain_id: u64,
    form: Form,
    registry: Option<[u8; 20]>,
    hashes: &[[u8; 32]],
    calldata_override: Option<Vec<u8>>,
    fees: Fees,
    nonce: u64,
) -> Result<(Vec<u8>, [u8; 32]), Trouble> {
    let from = cryptox::address_of_privkey(key).ok_or(Trouble::Transport(Broke::KeyRange))?;
    let (to, data) = target(form, registry, hashes, calldata_override, from)?;
    let unsigned = Unsigned {
        chain_id,
        nonce,
        max_priority_fee: fees.priority,
        max_fee: fees.max_fee,
        gas: fees.gas_limit,
        to,
        value: 0,
        data,
    };
    unsigned.sign(key).ok_or(Trouble::Transport(Broke::Unsigned))
}

#[allow(clippy::too_many_arguments)]
pub fn sign_plain(key: &[u8; 32], chain_id: u64, to: [u8; 20], value: u128, data: &[u8], fees: Fees, nonce: u64) -> Result<(Vec<u8>, [u8; 32]), Trouble> {
    let unsigned = Unsigned { chain_id, nonce, max_priority_fee: fees.priority, max_fee: fees.max_fee, gas: fees.gas_limit, to, value, data: data.to_vec() };
    unsigned.sign(key).ok_or(Trouble::Transport(Broke::Unsigned))
}

pub fn target(form: Form, registry: Option<[u8; 20]>, hashes: &[[u8; 32]], calldata_override: Option<Vec<u8>>, _from: [u8; 20]) -> Result<([u8; 20], Vec<u8>), Trouble> {
    Ok(match form {
        Form::Registry => {
            let r = registry.ok_or(Trouble::Transport(Broke::NoRegistry))?;
            (r, calldata_override.unwrap_or_else(|| registry_calldata(hashes)))
        }
    })
}

pub fn submit(ep: &mut dyn Endpoint, raw: &[u8], hash: &[u8; 32]) -> Result<(), Trouble> {
    crate::seam();
    let sent = ep.call("eth_sendRawTransaction", &Value::Arr(vec![Value::Str(hexfmt::encode(raw))]))?;
    let echoed = sent.as_str().and_then(hexfmt::decode).unwrap_or_default();
    if echoed != hash {
        return Err(Trouble::Transport(Broke::EchoNotOurs));
    }
    Ok(())
}

pub fn confirm(ep: &mut dyn Endpoint, hash: &[u8; 32], wait: std::time::Duration) -> Confirm {
    confirm_each(&mut [ep], hash, wait, &RECEIPT_BACKOFF)
}

pub const RECEIPT_BACKOFF: [std::time::Duration; 4] = [
    std::time::Duration::from_millis(250),
    std::time::Duration::from_millis(500),
    std::time::Duration::from_millis(1000),
    std::time::Duration::from_millis(2000),
];

#[derive(Clone)]
enum Said {
    Has((u64, u64)),
    NotYet,
    Odd,
    Failed(String),
    Lost,
}

fn said_of(asked: &Option<Result<crate::wire::W, Trouble>>) -> Said {
    match asked {
        None => Said::Lost,
        Some(Err(e)) => Said::Failed(format!("{e:?}")),
        Some(Ok(r)) if r.is_null() => Said::NotYet,
        Some(Ok(r)) => match (tx::qty_u64(r, "status"), tx::qty_u64(r, "blockNumber")) {
            (Some(status), Some(block_number)) => Said::Has((status, block_number)),
            _ => Said::Odd,
        },
    }
}

fn still_open(said: &[(usize, Said)], pending: &[usize], places: &[String]) -> bool {
    let mut has: Vec<((u64, u64), Vec<&str>)> = Vec::new();
    for (i, s) in said {
        if let Said::Has(r) = s {
            match has.iter_mut().find(|(g, _)| g == r) {
                Some((_, at)) => at.push(places[*i].as_str()),
                None => has.push((*r, vec![places[*i].as_str()])),
            }
        }
    }
    let waiting = pending.iter().map(|i| places[*i].as_str());
    has.iter().any(|(_, at)| crate::endpoints::distinct_places(at.iter().copied().chain(waiting.clone())) >= 2) || crate::endpoints::distinct_places(waiting) >= 2
}

fn two_alike(said: &[(usize, Said)], places: &[String]) -> bool {
    said.iter().any(|(_, s)| matches!(s, Said::Has(r) if crate::endpoints::distinct_places(said.iter().filter(|(_, x)| matches!(x, Said::Has(y) if y == r)).map(|(j, _)| places[*j].as_str())) >= 2))
}

type Mail<R> = std::sync::Arc<std::sync::Mutex<Option<R>>>;

fn mailboxes<R>(n: usize) -> Vec<Mail<R>> {
    (0..n).map(|_| std::sync::Arc::new(std::sync::Mutex::new(None))).collect()
}

fn busy<R>(m: &Mail<R>) -> bool {
    std::sync::Arc::strong_count(m) > 1
}

fn carried<R>(mail: &[Mail<R>]) -> Vec<(usize, R)> {
    mail.iter().enumerate().filter(|(_, m)| !busy(m)).filter_map(|(i, m)| m.lock().unwrap_or_else(|e| e.into_inner()).take().map(|r| (i, r))).collect()
}

fn settled<R>(mail: &[Mail<R>], until: std::time::Instant) -> Vec<(usize, R)> {
    while mail.iter().any(busy) && std::time::Instant::now() < until {
        crate::action::step_aside(std::time::Duration::from_millis(1));
    }
    carried(mail)
}

fn with_carried(came: Vec<(usize, Said)>, before: &[(usize, Said)]) -> Vec<(usize, Said)> {
    let mut all = came;
    let late: Vec<(usize, Said)> = before.iter().filter(|(i, _)| !all.iter().any(|(j, _)| j == i)).cloned().collect();
    all.extend(late);
    all
}

fn at_once<R: Clone + Send + 'static>(
    eps: &mut [&mut dyn Endpoint],
    mail: &[Mail<R>],
    ask: impl Fn(&mut dyn Endpoint) -> R + Send + Sync + 'static,
    lost: impl Fn() -> R,
    mut enough: impl FnMut(&[(usize, &R)], &[usize]) -> bool,
    answered: impl Fn(&R) -> bool,
    kept: impl Fn(&R) -> bool,
) -> Vec<(usize, R)> {
    let ask = std::sync::Arc::new(ask);
    let many = eps.len() > 1;
    let mut at: Vec<usize> = Vec::new();
    let mut items: Vec<crate::endpoints::Where<(Box<dyn Endpoint + Send>, Mail<R>), &mut dyn Endpoint>> = Vec::new();
    for (i, ep) in eps.iter_mut().enumerate() {
        if busy(&mail[i]) {
            continue;
        }
        at.push(i);
        let copy = if many { ep.another() } else { None };
        items.push(match copy {
            Some(c) => crate::endpoints::Where::Away((c, mail[i].clone())),
            None => crate::endpoints::Where::Here(&mut **ep),
        });
    }
    let away = ask.clone();
    let seen = at.clone();
    let got = crate::endpoints::until_enough_here(
        items,
        move |(mut ep, m): (Box<dyn Endpoint + Send>, Mail<R>)| {
            let r = away(ep.as_mut());
            *m.lock().unwrap_or_else(|e| e.into_inner()) = Some(r.clone());
            r
        },
        |ep: &mut dyn Endpoint| ask(ep),
        lost,
        |slots| {
            let came: Vec<(usize, &R)> = seen.iter().zip(slots).filter_map(|(i, s)| s.as_ref().map(|r| (*i, r))).collect();
            let pending: Vec<usize> = seen.iter().zip(slots).filter(|(_, s)| s.is_none()).map(|(i, _)| *i).collect();
            enough(&came, &pending)
        },
        answered,
    );
    let came: Vec<(usize, R)> = at.into_iter().zip(got).filter_map(|(i, g)| g.filter(&kept).map(|g| (i, g))).collect();
    for (i, _) in &came {
        mail[*i].lock().unwrap_or_else(|e| e.into_inner()).take();
    }
    came
}

struct Heard {
    latest: Vec<Option<Said>>,
    ever_answered: bool,
    last: Option<String>,
}

impl Heard {
    fn take(&mut self, i: usize, s: &Said) {
        match s {
            Said::Lost => return,
            Said::Has(_) | Said::NotYet => self.ever_answered = true,
            Said::Odd => {
                self.ever_answered = true;
                self.last = Some(Broke::Unread { method: "eth_getTransactionReceipt".into() }.evidence());
            }
            Said::Failed(e) => self.last = Some(e.clone()),
        }
        self.latest[i] = Some(s.clone());
    }

    fn verdict(self, places: &[String], names: &[String]) -> Confirm {
        let has: Vec<(String, (u64, u64))> = self.latest.iter().enumerate().filter_map(|(i, s)| match s {
            Some(Said::Has(r)) => Some((places[i].clone(), *r)),
            _ => None,
        }).collect();
        let has_names: Vec<String> = self.latest.iter().enumerate().filter(|(_, s)| matches!(s, Some(Said::Has(_)))).map(|(i, _)| names[i].clone()).collect();
        let not_yet: Vec<String> = self.latest.iter().enumerate().filter(|(_, s)| matches!(s, Some(Said::NotYet))).map(|(i, _)| names[i].clone()).collect();
        if !has.is_empty() {
            match taken(&has, not_yet.len()) {
                Taken::Counts((status, block_number)) => return Confirm::Included { status, block_number },
                Taken::Split => return Confirm::Split { has: has_names, not_yet },
                Taken::Differ => {}
            }
        }
        match self.ever_answered {
            true => Confirm::NotYet,
            false => Confirm::Unreachable(self.last.unwrap_or_else(|| Broke::NoEndpoint.evidence())),
        }
    }
}

pub fn confirm_each(eps: &mut [&mut dyn Endpoint], hash: &[u8; 32], wait: std::time::Duration, backoff: &[std::time::Duration]) -> Confirm {
    if eps.is_empty() {
        return Confirm::Unreachable(Broke::NoEndpoint.evidence());
    }
    let deadline = std::time::Instant::now() + wait;
    let q = Value::Arr(vec![Value::Str(hexfmt::encode(hash))]);
    let places: Vec<String> = eps.iter().map(|e| e.place()).collect();
    let names: Vec<String> = eps.iter().map(|e| e.name()).collect();
    let mail: Vec<Mail<Option<Result<crate::wire::W, Trouble>>>> = mailboxes(eps.len());
    let heads_mail: Vec<Mail<Option<u64>>> = mailboxes(eps.len());
    let mut heard = Heard { latest: vec![None; eps.len()], ever_answered: false, last: None };
    let mut round = 0usize;
    let split_pauses = crate::judge::not_yet_pauses();
    let mut split_rounds = 0usize;
    let mut seen = false;
    let mut base: Option<u64> = None;
    let mut watched = false;
    let mut ask_receipt = true;
    loop {
        let mut has: Vec<(String, (u64, u64))> = Vec::new();
        let mut has_names: Vec<String> = Vec::new();
        let mut not_yet: Vec<String> = Vec::new();
        let mut odd = false;
        let mut cut = false;
        if ask_receipt {
            let before: Vec<(usize, Said)> = carried(&mail).into_iter().map(|(i, r)| (i, said_of(&r))).collect();
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            if !wait.is_zero() && left.is_zero() {
                cut = true;
            }
            let within = (!wait.is_zero()).then(|| left.min(ONE_ASK));
            let asked = if cut {
                Vec::new()
            } else {
                let q = q.clone();
                let places = &places;
                let before = &before;
                at_once(
                    eps,
                    &mail,
                    move |ep| Some(match within {
                        None => ep.call("eth_getTransactionReceipt", &q),
                        Some(left) => ep.call_within("eth_getTransactionReceipt", &q, left),
                    }),
                    || None,
                    |came, pending| {
                        let said = with_carried(came.iter().map(|(i, r)| (*i, said_of(r))).collect(), before);
                        two_alike(&said, places)
                            || (!wait.is_zero() && said.iter().any(|(_, s)| matches!(s, Said::NotYet)) && !still_open(&said, pending, places))
                    },
                    |r| matches!(r, Some(Ok(_))),
                    Option::is_some,
                )
            };
            let beat = with_carried(asked.iter().map(|(i, r)| (*i, said_of(r))).collect(), &before);
            for (i, s) in &beat {
                heard.take(*i, s);
                match s {
                    Said::Has(receipt) => {
                        if !seen {
                            round = 0;
                        }
                        seen = true;
                        has.push((places[*i].clone(), *receipt));
                        has_names.push(names[*i].clone());
                    }
                    Said::Odd => odd = true,
                    Said::NotYet => not_yet.push(names[*i].clone()),
                    Said::Failed(_) | Said::Lost => {}
                }
            }
        }
        let none_had = has.is_empty();
        let all_not_yet = ask_receipt && none_had && !odd && !not_yet.is_empty();
        if !has.is_empty() && !cut {
            match taken(&has, not_yet.len()) {
                Taken::Counts((status, block_number)) => return Confirm::Included { status, block_number },
                Taken::Split if wait.is_zero() => match split_pauses.get(split_rounds) {
                    Some(pause) => {
                        split_rounds += 1;
                        crate::action::step_aside(*pause);
                        continue;
                    }
                    None => return Confirm::Split { has: has_names, not_yet },
                },
                Taken::Split | Taken::Differ => {}
            }
        }
        let now = std::time::Instant::now();
        if now >= deadline {
            for (i, r) in settled(&mail, deadline + ONE_ASK) {
                heard.take(i, &said_of(&r));
            }
            return heard.verdict(&places, &names);
        }
        let pause = backoff.get(round.min(backoff.len().saturating_sub(1))).map_or(std::time::Duration::ZERO, |p| (*p).min(deadline - now));
        round += 1;
        if !watched && !wait.is_zero() && !seen && all_not_yet && !cut {
            watched = true;
            base = crate::action::head_at_broadcast(hash);
            ask_receipt = base.is_none();
        }
        if !ask_receipt {
            let heads = crate::action::after_a_beat(pause, || heads_within(eps, &heads_mail, deadline, base));
            match (heads.iter().flatten().max(), base) {
                (Some(h), Some(b)) if *h <= b => continue,
                _ => {
                    base = None;
                    ask_receipt = true;
                    round = 0;
                }
            }
            continue;
        }
        crate::action::step_aside(pause);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    Counts((u64, u64)),
    Split,
    Differ,
}

pub fn taken(has: &[(String, (u64, u64))], not_yet: usize) -> Taken {
    let mut groups: Vec<((u64, u64), usize)> = Vec::new();
    for (_, r) in has {
        if !groups.iter().any(|(g, _)| g == r) {
            groups.push((*r, crate::endpoints::distinct_places(has.iter().filter(|(_, x)| x == r).map(|(n, _)| n.as_str()))));
        }
    }
    let two: Vec<(u64, u64)> = groups.iter().filter(|(_, n)| *n >= 2).map(|(g, _)| *g).collect();
    match (two.as_slice(), groups.as_slice()) {
        ([one], _) => Taken::Counts(*one),
        ([], [(one, n)]) if counts(*n, not_yet) => Taken::Counts(*one),
        ([], [_]) => Taken::Split,
        _ => Taken::Differ,
    }
}

pub fn counts(given: usize, not_yet: usize) -> bool {
    given >= 2 || (given == 1 && not_yet == 0)
}

fn heads_within(eps: &mut [&mut dyn Endpoint], mail: &[Mail<Option<u64>>], deadline: std::time::Instant, base: Option<u64>) -> Vec<Option<u64>> {
    let _ = carried(mail);
    let left = deadline.saturating_duration_since(std::time::Instant::now());
    if left.is_zero() {
        return Vec::new();
    }
    let left = left.min(ONE_ASK);
    let past = |h: &Option<u64>| matches!((h, base), (Some(h), Some(b)) if *h > b);
    at_once(
        eps,
        mail,
        move |ep| ep.call_within("eth_blockNumber", &Value::Arr(Vec::new()), left).ok().as_ref().and_then(crate::action::height),
        || None,
        |came, _| came.iter().any(|(_, h)| past(h)),
        Option::is_some,
        Option::is_some,
    )
    .into_iter()
    .map(|(_, h)| h)
    .collect()
}

pub const ONE_ASK: std::time::Duration = std::time::Duration::from_secs(5);

#[cfg(test)]
mod fee_tests {
    use super::*;

    #[test]
    fn a_transfer_value_is_written_whole_and_as_before_where_it_fit() {
        let tx = |value: u128| Unsigned { chain_id: 1, nonce: 2, max_priority_fee: 3, max_fee: 4, gas: 21_000, to: [0x22; 20], value, data: Vec::new() };
        for v in [0u64, 1, 0x7f, 0x80, 0xff, 0x100, u64::MAX] {
            assert_eq!(tx(u128::from(v)).fields()[6], crate::rlp::quantity(v), "{v}");
        }
        let wide = u128::from(u64::MAX) + 1;
        assert_eq!(tx(wide).fields()[6], [&[0x89u8, 1][..], &[0u8; 8]].concat(), "nine bytes, the leading one first");
        assert_eq!(tx(u128::MAX).fields()[6], [&[0x90u8][..], &[0xffu8; 16]].concat());
    }

    fn history(tips: &[u64]) -> Value {
        Value::Obj(vec![(
            "reward".into(),
            Value::Arr(tips.iter().map(|t| Value::Arr(vec![Value::Str(format!("0x{t:x}"))])).collect()),
        )])
    }

    #[test]
    fn the_fee_rule_reads_the_chain_and_holds_its_ceiling() {
        assert_eq!(tip_of(&history(&[5, 1, 4, 2, 3])), Some(3));
        assert_eq!(tip_of(&history(&[4, 1, 3, 2])), Some(2));
        assert_eq!(tip_of(&history(&[])), None);
        assert_eq!(tip_of(&Value::Null), None);
        assert_eq!(tip_of(&Value::Obj(vec![("reward".into(), Value::Arr(vec![Value::Arr(vec![Value::Str("0xzz".into())])]))])), None);
        assert_eq!(Fees::of(Some(10), Some(3)), Fees { max_fee: 23, priority: 3, gas_limit: GAS_LIMIT, from_chain: true, data: 0 });
        assert_eq!(Fees::of(Some(10), Some(PRIORITY_FEE * 3)).priority, PRIORITY_FEE);
        assert_eq!(Fees::of(Some(10), None).priority, PRIORITY_FEE);
        assert_eq!(Fees::of(Some(0), Some(0)), Fees { max_fee: 0, priority: 0, gas_limit: GAS_LIMIT, from_chain: true, data: 0 });
        assert_eq!(Fees::of(Some(u64::MAX), Some(1)).max_fee, u64::MAX);
        assert_eq!(Fees::of(None, Some(1)), Fees::fallback());
        assert!(!Fees::fallback().from_chain);
        let even = Fees::of(Some(PRIORITY_FEE), Some(PRIORITY_FEE * 5));
        assert_eq!((even.max_fee, even.priority), (MAX_FEE, PRIORITY_FEE));
        assert!(even.from_chain);
    }

    #[test]
    fn the_cap_is_the_gas_cap_and_the_data_charge_and_nothing_else_adds_it() {
        let f = Fees { max_fee: 23, priority: 3, gas_limit: 45_000, from_chain: true, data: 0 };
        assert_eq!(f.cap_wei(), 23 * 45_000, "a chain that charges no data: the gas cap alone");
        let op = f.with_data(7_000);
        assert_eq!(op.cap_wei(), 23 * 45_000 + 7_000, "a chain that charges for data: both");
        assert_eq!(op.at_gas(30_000), 23 * 30_000 + 7_000, "an amount at a gas count carries the data charge once");
        assert_eq!(Fees { max_fee: u64::MAX, gas_limit: u64::MAX, ..op.with_data(u128::MAX) }.cap_wei(), u128::MAX, "the widest never wraps");
        assert_eq!(Fees::fallback().data, 0);
        assert_eq!(Fees::of(Some(10), Some(3)).data, 0);
        assert_eq!(op.with_estimate(30_000).data, 7_000, "a new limit keeps the charge");
        assert_eq!(Fees::replacing(op, f.with_data(9_000)).data, 9_000, "a resend carries the charge read now");
        let d = op.draft(10, [0x22; 20], 5, &[1, 2]);
        assert_eq!((d.chain_id, d.nonce, d.max_priority_fee, d.max_fee, d.gas, d.to, d.value, d.data.as_slice()), (10, u64::MAX, 3, 23, 45_000, [0x22; 20], 5, &[1u8, 2][..]), "the transaction priced is the one sent, its nonce at the widest");
    }

    #[test]
    fn blocks_that_paid_no_priority_fee_are_not_counted() {
        assert_eq!(tip_of(&history(&[0, 5, 0, 1, 3])), Some(3), "three paid blocks: their median");
        assert_eq!(tip_of(&history(&[0, 4, 0, 2])), Some(2), "two paid blocks: the lower middle");
        assert_eq!(tip_of(&history(&[0, 0, 0, 7, 0])), Some(7), "one paid block among empty ones");
        assert_eq!(tip_of(&history(&[0, 0, 0])), Some(0), "every block empty: zero");
        assert_eq!(tip_of(&history(&[0])), Some(0));
        assert_eq!(tip_of(&history(&[])), None);
        let half_read = Value::Obj(vec![("reward".into(), Value::Arr(vec![Value::Arr(vec![Value::Str("0x0".into())]), Value::Arr(vec![Value::Str("0xzz".into())])]))]);
        assert_eq!(tip_of(&half_read), None, "an unreadable entry is unread, zeros or not");
        assert_eq!(Fees::of(Some(10), tip_of(&history(&[0, 0, 0]))).priority, 0, "all zero: no priority fee");
    }

    #[test]
    fn one_sent_before_goes_again_as_it_was_unless_what_was_read_says_it_no_longer_can() {
        let old = Fees { max_fee: 1_000, priority: 100, gas_limit: 45_000, from_chain: true, data: 0 };
        let now = Fees { max_fee: 2_000, priority: 100, gas_limit: 30_000, from_chain: true, data: 7 };
        let same = Again::Same(Fees { data: 7, ..old });
        for (form, base, estimate) in [("atTheCap", Some(1_000), Some(45_000)), ("priceUnread", None, Some(50_000)), ("gasUnread", Some(5_000), None), ("neitherRead", None, None)] {
            assert_eq!(again(old, base, estimate, now), same, "{form}");
        }
        assert_eq!(again(old, Some(1_001), Some(20_000), now), Again::Anew(Fees { max_fee: 2_000, priority: 110, gas_limit: 45_000, from_chain: true, data: 7 }), "one past the cap: the price now, the tip a tenth above");
        assert_eq!(again(old, Some(10), Some(45_001), Fees { max_fee: 30, gas_limit: 67_502, ..now }), Again::Anew(Fees { max_fee: 1_100, priority: 110, gas_limit: 67_502, from_chain: true, data: 7 }), "too little gas: more of it, each a tenth above though the price fell");
        let (raw, _) = sign_plain(&[7u8; 32], 1, [0x22; 20], 5_000_000_000_000, &[0xab], old, 3).expect("signed");
        assert_eq!((Fees::of_raw(&raw), value_of_raw(&raw)), (Some(old), Some(5_000_000_000_000)), "read back from the bytes");
        assert_eq!((Fees::of_raw(&[]), Fees::of_raw(b"\x02nothing")), (None, None), "bytes that do not read say nothing");
        for estimate in [1u64, 2, 3, 21_000, 30_001] {
            assert_eq!(estimate_within(limit_for(estimate)), estimate, "the estimate a limit came of");
        }
    }

    #[test]
    fn the_gas_limit_follows_the_estimate() {
        assert_eq!(limit_for(0), 0);
        assert_eq!(limit_for(1), 2);
        assert_eq!(limit_for(21_000), 31_500);
        assert_eq!(limit_for(25_001), 37_502);
        assert_eq!(limit_for(133_333), 200_000);
        assert_eq!(limit_for(133_334), 200_001);
        assert_eq!(limit_for(GAS_LIMIT), 300_000);
        assert_eq!(limit_for(u64::MAX), u64::MAX);
        let f = Fees::of(Some(10), Some(3)).with_estimate(30_000);
        assert_eq!((f.max_fee, f.priority, f.gas_limit), (23, 3, 45_000));
        assert_eq!(f.cap_wei(), 23 * 45_000);
        assert_eq!(Fees::fallback().gas_limit, GAS_LIMIT);
        assert_eq!(fee_cap_wei(), MAX_FEE as u128 * GAS_LIMIT as u128);
    }

    #[test]
    fn a_base_fee_is_read_one_way() {
        let b = |x: &str| Value::Obj(vec![("baseFeePerGas".into(), Value::Str(x.into()))]);
        assert_eq!(base_fee_of(&b("0x3b9aca00")), Some(1_000_000_000));
        assert_eq!(base_fee_of(&b("0x00000000000000000000000000000001")), Some(1));
        assert_eq!(base_fee_of(&b("0xffffffffffffffff")), Some(u64::MAX));
        assert_eq!(base_fee_of(&b("0x8000000000000000")), Some(1 << 63));
        for bad in ["0x10000000000000000", "0x", "1", "0xzz", "0x000000000000000000000000000000001"] {
            assert_eq!(base_fee_of(&b(bad)), None, "{bad}");
        }
        assert_eq!(base_fee_of(&Value::Obj(Vec::new())), None);
        assert_eq!(Fees::of(base_fee_of(&b("0x8000000000000000")), Some(1)).max_fee, u64::MAX, "doubled saturates");
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OnChain {
    pub hash: [u8; 32],
    pub tx: [u8; 32],
    pub block: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotSaid {
    Head(Trouble),
    Logs(crate::scan::Refusal),
}

impl NotSaid {
    pub fn trouble(&self) -> Option<Trouble> {
        use crate::scan::{Asked, Refusal};
        match self {
            NotSaid::Head(t) => Some(t.clone()),
            NotSaid::Logs(Refusal::Unanswered { asked: Asked::Declined { said, .. }, .. }) => Some(Trouble::Node(said.clone())),
            NotSaid::Logs(Refusal::Unanswered { asked: Asked::Broke { broke, .. }, .. }) => Some(Trouble::Transport(broke.clone())),
            NotSaid::Logs(_) => None,
        }
    }

    pub fn cut(&self) -> bool {
        match self {
            NotSaid::Logs(r) => r.cut(),
            NotSaid::Head(_) => false,
        }
    }

    pub fn evidence(&self) -> String {
        match self {
            NotSaid::Head(t) => format!("eth_blockNumber {t:?}"),
            NotSaid::Logs(r) => format!("{}:{}", r.code(), r.detail()),
        }
    }
}

pub fn on_chain(ep: &mut dyn Endpoint, chain: u64, registries: &[[u8; 20]], from: &[u8; 20], hashes: &[[u8; 32]], start: u64) -> Result<Vec<OnChain>, NotSaid> {
    if hashes.is_empty() {
        return Ok(Vec::new());
    }
    held(ep, chain, registries, from, hashes, start).map(|h| h.found)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub found: Vec<OnChain>,
    pub latest: Option<u64>,
}

pub fn held(ep: &mut dyn Endpoint, chain: u64, registries: &[[u8; 20]], from: &[u8; 20], hashes: &[[u8; 32]], start: u64) -> Result<Held, NotSaid> {
    crate::seam();
    let head = head_of(ep).map_err(NotSaid::Head)?;
    let t0 = crate::scan::topic0();
    let filter = crate::scan::LogFilter { addresses: registries.to_vec(), topics: vec![crate::scan::Topic::One(t0), crate::scan::Topic::One(word_of(from)), crate::scan::Topic::Any] };
    let logs = crate::scan::logs_over_window(ep, chain, &filter, start.min(head), head).map_err(NotSaid::Logs)?;
    Ok(held_in(&logs, registries, from, hashes))
}

#[allow(clippy::too_many_arguments)]
pub fn held_among(ep: &mut dyn Endpoint, chain: u64, registries: &[[u8; 20]], lineage: &[[u8; 20]], from: &[u8; 20], hashes: &[[u8; 32]], start: u64, head: Option<u64>, nodes: &str) -> Result<Held, NotSaid> {
    crate::seam();
    let head = match head {
        Some(h) => h,
        None => head_of(ep).map_err(NotSaid::Head)?,
    };
    let filter = crate::scan::lineage_filter(registries, lineage);
    let logs = crate::scan::logs_judged_over(ep, chain, &filter, start.min(head), head.max(start), nodes).map_err(NotSaid::Logs)?;
    Ok(held_in(&logs, registries, from, hashes))
}

#[allow(clippy::too_many_arguments)]
pub fn held_among_asks(ep: &dyn Endpoint, chain: u64, registries: &[[u8; 20]], lineage: &[[u8; 20]], start: u64, head: u64, nodes: &str) -> Vec<crate::rpc::Ask<'static>> {
    let filter = crate::scan::lineage_filter(registries, lineage);
    crate::scan::log_asks(ep, chain, &filter, start.min(head), head.max(start), Some(nodes))
}

fn word_of(a: &[u8; 20]) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[12..].copy_from_slice(a);
    w
}

fn anchors_of<'a>(logs: &'a [crate::wire::W], registries: &'a [[u8; 20]], senders: &'a [[u8; 32]]) -> impl Iterator<Item = ([u8; 32], Option<[u8; 32]>, u64)> + 'a {
    let t0 = crate::scan::topic0();
    let h32 = |w: Option<&crate::wire::W>| -> Option<[u8; 32]> { hexfmt::decode(w?.as_str()?)?.try_into().ok() };
    logs.iter().filter_map(move |log| {
        let address = log.member("address").and_then(|a| a.as_str()).and_then(hexfmt::decode);
        let topics = log.member("topics").and_then(|t| t.as_arr()).unwrap_or(&[]);
        let (Some(t), Some(s), Some(hash)) = (h32(topics.first()), h32(topics.get(1)), h32(topics.get(2))) else { return None };
        if !address.is_some_and(|a| registries.iter().any(|r| a[..] == r[..])) || t != t0 || !senders.contains(&s) {
            return None;
        }
        let block = log.member("blockNumber").and_then(|b| b.as_str()).and_then(quantity)?;
        Some((hash, h32(log.member("transactionHash")), block))
    })
}

fn held_in(logs: &[crate::wire::W], registries: &[[u8; 20]], from: &[u8; 20], hashes: &[[u8; 32]]) -> Held {
    let mut out = Held::default();
    let me = [word_of(from)];
    for (hash, tx, block) in anchors_of(logs, registries, &me) {
        let Some(tx) = tx else { continue };
        out.latest = Some(out.latest.map_or(block, |l| l.max(block)));
        if !hashes.contains(&hash) {
            continue;
        }
        match out.found.iter_mut().find(|f| f.hash == hash) {
            Some(f) if f.block <= block => {}
            Some(f) => *f = OnChain { hash, tx, block },
            None => out.found.push(OnChain { hash, tx, block }),
        }
    }
    out.found.sort_by_key(|f| (f.block, f.hash));
    out
}

pub fn latest_of(ep: &mut dyn Endpoint, chain: u64, registries: &[[u8; 20]], senders: &[[u8; 20]], hashes: &[[u8; 32]], start: u64) -> Result<Option<u64>, NotSaid> {
    crate::seam();
    if senders.is_empty() || hashes.is_empty() {
        return Ok(None);
    }
    let head = head_of(ep).map_err(NotSaid::Head)?;
    let words: Vec<[u8; 32]> = senders.iter().map(word_of).collect();
    let t0 = crate::scan::topic0();
    let filter = crate::scan::LogFilter { addresses: registries.to_vec(), topics: vec![crate::scan::Topic::One(t0), crate::scan::Topic::AnyOf(words.clone()), crate::scan::Topic::Any] };
    let logs = crate::scan::logs_over_window(ep, chain, &filter, start.min(head), head).map_err(NotSaid::Logs)?;
    Ok(latest_in(&logs, registries, &words, hashes))
}

#[allow(clippy::too_many_arguments)]
pub fn latest_among(ep: &mut dyn Endpoint, chain: u64, registries: &[[u8; 20]], lineage: &[[u8; 20]], senders: &[[u8; 20]], hashes: &[[u8; 32]], start: u64, head: Option<u64>, nodes: &str) -> Result<Option<u64>, NotSaid> {
    crate::seam();
    if senders.is_empty() || hashes.is_empty() {
        return Ok(None);
    }
    let head = match head {
        Some(h) => h,
        None => head_of(ep).map_err(NotSaid::Head)?,
    };
    let filter = crate::scan::lineage_filter(registries, lineage);
    let logs = crate::scan::logs_judged_over(ep, chain, &filter, start.min(head), head.max(start), nodes).map_err(NotSaid::Logs)?;
    let words: Vec<[u8; 32]> = senders.iter().map(word_of).collect();
    Ok(latest_in(&logs, registries, &words, hashes))
}

fn latest_in(logs: &[crate::wire::W], registries: &[[u8; 20]], words: &[[u8; 32]], hashes: &[[u8; 32]]) -> Option<u64> {
    anchors_of(logs, registries, words).filter(|(hash, _, _)| hashes.contains(hash)).map(|(_, _, block)| block).max()
}

pub fn block_time(ep: &mut dyn Endpoint, number: u64) -> Result<u64, Trouble> {
    crate::seam();
    let w = crate::patience::ask(ep, "eth_getBlockByNumber", &block_time_params(number))?;
    crate::wire::to_core(&crate::wire::project(&w, &["timestamp"]))
        .and_then(|v| v.member("timestamp").and_then(|t| t.as_str()).and_then(quantity))
        .ok_or_else(|| Trouble::Transport(Broke::Unread { method: "eth_getBlockByNumber".into() }))
}

pub fn block_time_params(number: u64) -> Value {
    Value::Arr(vec![Value::Str(format!("0x{number:x}")), Value::Bool(false)])
}

#[cfg(test)]
mod wait_tests {
    use super::*;
    use crate::wire::{Body, W};

    struct Waited {
        name: &'static str,
        heads: Vec<Option<u64>>,
        receipts: Vec<Result<Option<u64>, ()>>,
        asked: Vec<&'static str>,
        at: Vec<std::time::Instant>,
    }

    impl Waited {
        fn new(name: &'static str, heads: Vec<Option<u64>>, receipts: Vec<Result<Option<u64>, ()>>) -> Waited {
            Waited { name, heads, receipts, asked: Vec::new(), at: Vec::new() }
        }
    }

    fn nth<T: Clone>(xs: &[T], n: usize) -> T {
        xs.get(n).or(xs.last()).cloned().expect("a scene")
    }

    impl Endpoint for Waited {
        fn call(&mut self, method: &str, _: &Value) -> Result<W, Trouble> {
            let refused = || Trouble::Node("{\"code\":-32000,\"message\":\"unavailable\"}".into());
            match method {
                "eth_blockNumber" => {
                    let n = self.asked.iter().filter(|m| **m == "head").count();
                    self.asked.push("head");
                    nth(&self.heads, n).map(|h| W::of(Body::Str(format!("0x{h:x}")))).ok_or_else(refused)
                }
                "eth_getTransactionReceipt" => {
                    let n = self.asked.iter().filter(|m| **m == "receipt").count();
                    self.asked.push("receipt");
                    self.at.push(std::time::Instant::now());
                    match nth(&self.receipts, n) {
                        Ok(Some(b)) => Ok(crate::wire::parse(format!("{{\"blockHash\":\"0x{}\",\"blockNumber\":\"0x{b:x}\",\"status\":\"0x1\"}}", "ab".repeat(32)).as_bytes()).expect("json")),
                        Ok(None) => Ok(W::of(Body::Null)),
                        Err(()) => Err(refused()),
                    }
                }
                _ => Ok(W::of(Body::Null)),
            }
        }
        fn name(&self) -> String {
            self.name.into()
        }
        fn place(&self) -> String {
            self.name.into()
        }
    }

    const LONG: std::time::Duration = std::time::Duration::from_secs(30);

    fn broadcast_at_0x10() -> crate::action::Opened {
        let a = crate::action::open(None);
        crate::action::note("held", "eth_blockNumber", &Value::Arr(Vec::new()), &W::of(Body::Str("0x10".into())));
        crate::action::sent("held", Some(&[1; 32]));
        a
    }

    #[test]
    fn a_wait_asks_the_head_until_it_moves_and_then_the_receipt() {
        let mut node = Waited::new("resumed", vec![Some(0x10)], vec![Ok(None), Ok(Some(0x10))]);
        let got = confirm_each(&mut [&mut node], &[1; 32], LONG, &[]);
        assert_eq!(got, Confirm::Included { status: 1, block_number: 0x10 });
        assert_eq!(node.asked, ["receipt", "receipt"], "no head the broadcast went out on: the receipt each beat");
        let _action = broadcast_at_0x10();
        let mut node = Waited::new("taker", vec![Some(0x10), Some(0x10), Some(0x10), Some(0x11)], vec![Ok(None), Ok(Some(0x11))]);
        let got = confirm_each(&mut [&mut node], &[1; 32], LONG, &[]);
        assert_eq!(got, Confirm::Included { status: 1, block_number: 0x11 });
        assert_eq!(node.asked, ["receipt", "head", "head", "head", "head", "receipt"], "the head until it moved, then the receipt");
        let mut node = Waited::new("taker", vec![None], vec![Ok(None), Ok(None), Ok(Some(0x10))]);
        let got = confirm_each(&mut [&mut node], &[1; 32], LONG, &[]);
        assert_eq!(got, Confirm::Included { status: 1, block_number: 0x10 });
        assert_eq!(node.asked, ["receipt", "head", "receipt", "receipt"], "a head that does not read: the receipt each beat");
        let mut node = Waited::new("taker", vec![Some(0x10), Some(0x11)], vec![Ok(None), Ok(None), Ok(Some(0x12))]);
        let got = confirm_each(&mut [&mut node], &[1; 32], LONG, &[]);
        assert_eq!(got, Confirm::Included { status: 1, block_number: 0x12 });
        assert_eq!(node.asked, ["receipt", "head", "head", "receipt", "receipt"], "past the head it started on, the receipt each beat, its head watched no more");
        let mut node = Waited::new("late", vec![Some(0x11), Some(0x12)], vec![Ok(None), Ok(Some(0x11))]);
        let got = confirm_each(&mut [&mut node], &[1; 32], LONG, &[]);
        assert_eq!(got, Confirm::Included { status: 1, block_number: 0x11 });
        assert_eq!(node.asked, ["receipt", "head", "receipt"], "the head already past the broadcast's: the receipt next");
    }

    #[test]
    fn a_wait_on_the_lower_of_two_chains_watches_that_chains_head() {
        let none = Value::Arr(Vec::new());
        let raw = [0x02u8, 0xf8, 0x6b, 0x01];
        let tx = zikaron::cryptox::keccak256(&raw);
        let broadcast = Value::Arr(vec![Value::Str(hexfmt::encode(&raw))]);
        let wait = std::time::Duration::from_secs(5);
        {
            let _action = crate::action::open(None);
            let mut high = crate::endpoints::remembering("high", Box::new(Waited::new("high", vec![Some(0x1000)], vec![Ok(None)])));
            let mut low = crate::endpoints::remembering("low", Box::new(Waited::new("low", vec![Some(0x10)], vec![Ok(None)])));
            high.call("eth_blockNumber", &none).expect("the higher chain's head");
            low.call("eth_blockNumber", &none).expect("the lower chain's head");
            let _ = low.call(crate::rpc::BROADCAST, &broadcast);
            assert_eq!(crate::action::head_at_broadcast(&tx), Some(0x10), "the lower chain's own head");
            let mut node = Waited::new("low", vec![Some(0x10), Some(0x11)], vec![Ok(None), Ok(Some(0x11))]);
            let started = std::time::Instant::now();
            let got = confirm_each(&mut [&mut node], &tx, wait, &[]);
            assert_eq!(got, Confirm::Included { status: 1, block_number: 0x11 }, "read, never \"not yet\" at the deadline");
            assert!(started.elapsed() < wait / 2, "in a moment: {:?}", started.elapsed());
            assert_eq!(node.asked, ["receipt", "head", "head", "receipt"], "that chain's head until it passed 0x10, then the receipt");
        }
        let _action = crate::action::open(None);
        let mut high = crate::endpoints::remembering("high", Box::new(Waited::new("high", vec![Some(0x1000)], vec![Ok(None)])));
        let mut a = crate::endpoints::remembering("low-a", Box::new(Waited::new("low-a", vec![Some(0x12)], vec![Ok(None)])));
        let mut b = crate::endpoints::remembering("low-b", Box::new(Waited::new("low-b", vec![Some(0x11)], vec![Ok(None)])));
        for n in [&mut high, &mut a, &mut b] {
            n.call("eth_blockNumber", &none).expect("a head");
        }
        let _ = a.call(crate::rpc::BROADCAST, &broadcast);
        let _ = b.call(crate::rpc::BROADCAST, &broadcast);
        assert_eq!(crate::action::head_at_broadcast(&tx), Some(0x12), "kept by the node that went first, unset by none");
        let mut node = Waited::new("low-a", vec![Some(0x12), Some(0x13)], vec![Ok(None), Ok(Some(0x13))]);
        let got = confirm_each(&mut [&mut node], &tx, wait, &[]);
        assert_eq!(got, Confirm::Included { status: 1, block_number: 0x13 });
        assert_eq!(node.asked, ["receipt", "head", "head", "receipt"], "the head watched past 0x12, then the receipt");
    }

    #[test]
    fn at_the_deadline_not_yet_only_where_a_node_answered_the_receipt_question() {
        let beat = [std::time::Duration::from_millis(10)];
        let wait = std::time::Duration::from_millis(100);
        let _action = broadcast_at_0x10();
        let mut still = Waited::new("taker", vec![Some(0x10)], vec![Ok(None)]);
        assert_eq!(confirm_each(&mut [&mut still], &[1; 32], wait, &beat), Confirm::NotYet);
        assert_eq!(still.asked.iter().filter(|m| **m == "receipt").count(), 1, "the head stood still: the receipt asked once");
        let mut dark = Waited::new("taker", vec![Some(0x10)], vec![Err(())]);
        assert!(matches!(confirm_each(&mut [&mut dark], &[1; 32], wait, &beat), Confirm::Unreachable(_)));
        assert!(!dark.asked.contains(&"head"), "no head asked: {:?}", dark.asked);
    }

    #[test]
    fn once_one_node_gives_the_receipt_the_beats_start_again() {
        let long = std::time::Duration::from_millis(1500);
        let beats = [std::time::Duration::ZERO, std::time::Duration::ZERO, long, long];
        let mut first = Waited::new("first", vec![None], vec![Ok(None), Ok(None), Ok(Some(0x10))]);
        let mut behind = Waited::new("behind", vec![Some(0x10)], vec![Ok(None), Ok(Some(0x10))]);
        let got = confirm_each(&mut [&mut first, &mut behind], &[1; 32], LONG, &beats);
        assert_eq!(got, Confirm::Included { status: 1, block_number: 0x10 });
        let gap = behind.at[1].duration_since(behind.at[0]);
        assert!(gap < long / 2, "the node behind asked again after the shortest beat: {gap:?}");
    }

    #[test]
    fn two_nodes_giving_the_same_receipt_count_and_the_one_behind_is_not_waited_for() {
        let mut a = Waited::new("a", vec![Some(0x12)], vec![Ok(Some(0x10))]);
        let mut b = Waited::new("b", vec![Some(0x12)], vec![Ok(Some(0x10))]);
        let mut behind = Waited::new("behind", vec![Some(0x0e)], vec![Ok(None)]);
        let got = confirm_each(&mut [&mut a, &mut b, &mut behind], &[1; 32], LONG, &[]);
        assert_eq!(got, Confirm::Included { status: 1, block_number: 0x10 });
        assert_eq!(behind.asked.iter().filter(|m| **m == "receipt").count(), 1, "asked once, never waited for");
        let (mut a, mut b, mut behind) = (Waited::new("a", vec![], vec![Ok(Some(0x10))]), Waited::new("b", vec![], vec![Ok(Some(0x10))]), Waited::new("behind", vec![], vec![Ok(None)]));
        assert_eq!(confirm_each(&mut [&mut a, &mut b, &mut behind], &[1; 32], std::time::Duration::ZERO, &[]), Confirm::Included { status: 1, block_number: 0x10 }, "one look: two alike count");
    }

    #[test]
    fn one_nodes_receipt_alone_does_not_count_and_tables_of_two_and_one_are_as_before() {
        let wait = std::time::Duration::from_millis(60);
        let mut a = Waited::new("a", vec![Some(0x12)], vec![Ok(Some(0x10))]);
        let mut b = Waited::new("b", vec![Some(0x0e)], vec![Ok(None)]);
        let mut c = Waited::new("c", vec![Some(0x0e)], vec![Ok(None)]);
        assert_eq!(confirm_each(&mut [&mut a, &mut b, &mut c], &[1; 32], wait, &[]), Confirm::Split { has: vec!["a".into()], not_yet: vec!["b".into(), "c".into()] });
        let mut a = Waited::new("a", vec![Some(0x12)], vec![Ok(Some(0x10))]);
        let mut b = Waited::new("b", vec![Some(0x0e)], vec![Ok(None)]);
        assert_eq!(confirm_each(&mut [&mut a, &mut b], &[1; 32], wait, &[]), Confirm::Split { has: vec!["a".into()], not_yet: vec!["b".into()] }, "a table of two waits for both");
        let mut one = Waited::new("one", vec![Some(0x12)], vec![Ok(Some(0x10))]);
        assert_eq!(confirm_each(&mut [&mut one], &[1; 32], wait, &[]), Confirm::Included { status: 1, block_number: 0x10 }, "a table of one: its node's word");
    }

    #[test]
    fn two_alike_receipts_count_beside_another_and_two_unlike_do_not() {
        let wait = std::time::Duration::from_millis(60);
        let mut a = Waited::new("a", vec![Some(0x12)], vec![Ok(Some(0x10))]);
        let mut b = Waited::new("b", vec![Some(0x12)], vec![Ok(Some(0x10))]);
        let mut other = Waited::new("other", vec![Some(0x12)], vec![Ok(Some(0x11))]);
        let got = confirm_each(&mut [&mut a, &mut b, &mut other], &[1; 32], wait, &[]);
        assert_eq!(got, Confirm::Included { status: 1, block_number: 0x10 }, "two alike count beside a third that differs");
        let mut a = Waited::new("a", vec![Some(0x12)], vec![Ok(Some(0x10))]);
        let mut other = Waited::new("other", vec![Some(0x12)], vec![Ok(Some(0x11))]);
        let got = confirm_each(&mut [&mut a, &mut other], &[1; 32], wait, &[]);
        assert!(!matches!(got, Confirm::Included { .. }), "a table of two whose receipts differ: {got:?}");
        assert_eq!(taken(&[("a".into(), (1, 0x10)), ("b".into(), (1, 0x11)), ("c".into(), (1, 0x10)), ("d".into(), (1, 0x11))], 0), Taken::Differ, "two against two");
        assert_eq!(taken(&[("a".into(), (1, 0x10))], 1), Taken::Split, "one beside a not yet: asked again");
        assert_eq!(taken(&[("a".into(), (1, 0x10))], 0), Taken::Counts((1, 0x10)), "one alone: counts");
    }

    #[test]
    fn one_place_written_twice_is_one_place_for_a_receipt() {
        let twice = |r: (u64, u64)| -> Vec<(String, (u64, u64))> { vec![("http://127.0.0.1:8545".into(), r), ("http://127.0.0.1:8545".into(), r)] };
        assert_eq!(taken(&twice((1, 0x10)), 1), Taken::Split, "one place twice beside a not yet");
        let mut three = twice((1, 0x10));
        three.push(("http://127.0.0.2:8545".into(), (1, 0x11)));
        assert_eq!(taken(&three, 0), Taken::Differ, "one place twice beside another receipt");
        three.push(("http://127.0.0.3:8545".into(), (1, 0x10)));
        assert_eq!(taken(&three, 0), Taken::Counts((1, 0x10)), "two places alike");
    }

}
