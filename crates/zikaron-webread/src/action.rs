use crate::wire::W;
use zikaron::json::Value;

pub const ASKS_DEFAULT: u64 = 256;

pub const ASKS_MIN: u64 = 1;

pub const ASKS_MAX: u64 = 1000;

pub fn cut_again<T>(got: &[T], answered: impl Fn(&T) -> bool, refused: impl Fn(&T) -> bool) -> Vec<usize> {
    if got.iter().any(answered) {
        return Vec::new();
    }
    (0..got.len()).filter(|i| refused(&got[*i])).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stands {
    Not,
    Pinned,
    Moving,
}

fn numbered(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Str(x)) if x.len() > 2 && x.starts_with("0x") && x[2..].bytes().all(|b| b.is_ascii_hexdigit()))
}

pub(crate) fn block_slots<'a>(method: &str, params: &'a Value) -> Vec<Option<&'a Value>> {
    let ps: &[Value] = match params {
        Value::Arr(xs) => xs,
        _ => &[],
    };
    match method {
        crate::rpc::GET_LOGS => ps.first().map(|f| vec![f.member("fromBlock"), f.member("toBlock")]).unwrap_or_else(|| vec![None]),
        "eth_getBlockByNumber" => vec![ps.first()],
        "eth_getCode" | "eth_getBalance" | "eth_call" | "eth_getStorageAt" | "eth_getProof" => vec![ps.last()],
        "eth_feeHistory" | "eth_estimateGas" => vec![ps.get(1)],
        _ => Vec::new(),
    }
}

pub(crate) fn names_a_block(method: &str, params: &Value) -> bool {
    let slots = block_slots(method, params);
    !slots.is_empty() && slots.into_iter().all(numbered)
}

pub(crate) fn stands(method: &str, params: &Value, answer: &W) -> Stands {
    if answer.is_null() {
        return Stands::Not;
    }
    let ps: &[Value] = match params {
        Value::Arr(xs) => xs,
        _ => &[],
    };
    let mined = |k: &str| answer.member(k).and_then(W::as_str).is_some();
    let pinned = |yes: bool| if yes { Stands::Pinned } else { Stands::Not };
    match method {
        "eth_chainId" => Stands::Pinned,
        "eth_blockNumber" => Stands::Moving,
        "eth_getLogs" => pinned(answer.as_arr().is_some() && names_a_block(method, params)),
        "eth_getBlockByNumber" | "eth_getCode" | "eth_getBalance" | "eth_call" | "eth_getStorageAt" | "eth_getProof" | "eth_feeHistory" | "eth_estimateGas" => pinned(names_a_block(method, params)),
        "eth_getBlockByHash" => Stands::Pinned,
        "eth_getTransactionByHash" => pinned(mined("blockHash")),
        "eth_getRawTransactionByHash" => pinned(raw_is(ps.first(), answer)),
        "eth_getTransactionReceipt" => pinned(mined("blockHash") && mined("blockNumber") && mined("status")),
        _ => Stands::Not,
    }
}

fn raw_is(asked: Option<&Value>, answer: &W) -> bool {
    let hash = asked.and_then(Value::as_str).and_then(zikaron::hexfmt::decode);
    let raw = answer.as_str().and_then(zikaron::hexfmt::decode);
    match (hash, raw) {
        (Some(h), Some(r)) => h.len() == 32 && !r.is_empty() && zikaron::cryptox::keccak256(&r)[..] == h[..],
        _ => false,
    }
}

pub(crate) fn logs_range(params: &Value) -> Option<(u64, u64)> {
    let f = params.as_arr()?.first()?;
    let n = |k: &str| numbered(f.member(k)).then(|| f.member(k).and_then(Value::as_str).and_then(|x| u64::from_str_radix(&x[2..], 16).ok()))?;
    Some((n("fromBlock")?, n("toBlock")?))
}

pub(crate) fn filter_rest(params: &Value) -> Option<Vec<u8>> {
    let xs = params.as_arr()?;
    if xs.len() != 1 {
        return None;
    }
    match &xs[0] {
        Value::Obj(ms) if ms.iter().all(|(k, _)| k != "blockHash") => Some(zikaron::json::canon_bytes(&Value::Obj(ms.iter().filter(|(k, _)| k != "fromBlock" && k != "toBlock").cloned().collect()))),
        _ => None,
    }
}

pub(crate) fn logs_within(answer: &W, from: u64, to: u64) -> Option<W> {
    let logs = answer.as_arr()?;
    let mut kept = Vec::new();
    for l in logs {
        let b = crate::settled::block_of(l)?;
        if (from..=to).contains(&b) {
            kept.push(crate::wire::write(l));
        }
    }
    crate::wire::parse(format!("[{}]", kept.join(",")).as_bytes())
}

pub(crate) fn asked_hash(params: &Value) -> Option<[u8; 32]> {
    let Value::Arr(ps) = params else { return None };
    ps.first().and_then(Value::as_str).and_then(zikaron::hexfmt::decode).and_then(|h| <[u8; 32]>::try_from(h).ok())
}

pub(crate) fn height(w: &W) -> Option<u64> {
    w.as_str().and_then(crate::send::quantity)
}

pub(crate) fn asked_raw(params: &Value) -> Option<[u8; 32]> {
    let Value::Arr(ps) = params else { return None };
    ps.first().and_then(Value::as_str).and_then(zikaron::hexfmt::decode).filter(|raw| !raw.is_empty()).map(|raw| zikaron::cryptox::keccak256(&raw))
}
