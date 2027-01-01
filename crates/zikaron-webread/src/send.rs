use crate::rlp;
use crate::rpc::{Broke, Trouble};
use crate::tx;
use zikaron::cryptox;
use zikaron::hexfmt;
use zikaron::json::Value;

pub const PRIORITY_FEE: u64 = 1_000_000_000;

pub const MAX_FEE: u64 = 3_000_000_000;

pub const GAS_LIMIT: u64 = 200_000;

pub const GAS_MAX: u64 = u64::MAX / 3 * 2;

pub fn limit_for(estimate: u64) -> u64 {
    u64::try_from((estimate as u128 * 3).div_ceil(2)).unwrap_or(u64::MAX)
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

pub(crate) fn quantity_128(x: &str) -> Option<u128> {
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

pub fn data_fee_call(payload: &[u8]) -> Vec<u8> {
    let word = |n: usize| {
        let mut w = [0u8; 32];
        w[24..].copy_from_slice(&(n as u64).to_be_bytes());
        w
    };
    let mut data = cryptox::keccak256(b"getL1Fee(bytes)")[..4].to_vec();
    data.extend_from_slice(&word(32));
    data.extend_from_slice(&word(payload.len()));
    data.extend_from_slice(payload);
    data.resize(4 + 64 + payload.len().div_ceil(32) * 32, 0);
    data
}

pub fn data_fee_of(answer: &Value) -> Option<u128> {
    let w = answer.as_str().and_then(hexfmt::decode).filter(|w| w.len() == 32 && w[..16].iter().all(|b| *b == 0))?;
    Some(u128::from_be_bytes(w[16..].try_into().ok()?))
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

pub(crate) fn quantity(x: &str) -> Option<u64> {
    let body = x.strip_prefix("0x")?;
    if body.is_empty() || body.len() > 16 || !body.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u64::from_str_radix(body, 16).ok()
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
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Confirm {
    Included { status: u64, block_number: u64 },
    NotYet,
    Unreachable(String),
    Split { has: Vec<String>, not_yet: Vec<String> },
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

pub fn nonce_params(from: &[u8; 20]) -> Value {
    Value::Arr(vec![Value::Str(hexfmt::encode(from)), Value::Str("pending".into())])
}

pub const RECEIPT_BACKOFF: [std::time::Duration; 4] = [
    std::time::Duration::from_millis(250),
    std::time::Duration::from_millis(500),
    std::time::Duration::from_millis(1000),
    std::time::Duration::from_millis(2000),
];

#[derive(Clone)]
#[derive(Debug, PartialEq, Eq)]
pub enum Said {
    Has((u64, u64)),
    NotYet,
    Odd,
    Failed(String),
    Lost,
}

pub(crate) fn said_of(asked: &Option<Result<crate::wire::W, Trouble>>) -> Said {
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

pub(crate) fn still_open(said: &[(usize, Said)], pending: &[usize], places: &[String]) -> bool {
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

pub(crate) fn two_alike(said: &[(usize, Said)], places: &[String]) -> bool {
    said.iter().any(|(_, s)| matches!(s, Said::Has(r) if crate::endpoints::distinct_places(said.iter().filter(|(_, x)| matches!(x, Said::Has(y) if y == r)).map(|(j, _)| places[*j].as_str())) >= 2))
}

pub(crate) fn with_carried(came: Vec<(usize, Said)>, before: &[(usize, Said)]) -> Vec<(usize, Said)> {
    let mut all = came;
    let late: Vec<(usize, Said)> = before.iter().filter(|(i, _)| !all.iter().any(|(j, _)| j == i)).cloned().collect();
    all.extend(late);
    all
}

pub(crate) struct Heard {
    pub(crate) latest: Vec<Option<Said>>,
    pub(crate) ever_answered: bool,
    pub(crate) last: Option<String>,
}

impl Heard {
    pub(crate) fn take(&mut self, i: usize, s: &Said) {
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

    pub(crate) fn verdict(self, places: &[String], names: &[String]) -> Confirm {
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

pub const ONE_ASK: std::time::Duration = std::time::Duration::from_secs(5);
