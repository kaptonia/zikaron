use crate::rpc::{self, Trouble};
use std::time::Duration;
use zikaron::json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    RateLimited,
    CutBeforeAnswer,
    ServerError,
    Timeout,
    Other,
}

pub const RATE_LIMITED: [Duration; 2] = [Duration::from_millis(300), Duration::from_millis(900)];

pub const SERVER_ERROR: [Duration; 1] = [Duration::from_millis(300)];

pub const TABLE: [(Class, &[Duration]); 5] = [
    (Class::RateLimited, &RATE_LIMITED),
    (Class::CutBeforeAnswer, &[]),
    (Class::ServerError, &SERVER_ERROR),
    (Class::Timeout, &[]),
    (Class::Other, &[]),
];

const RANGE_WORDS: [&str; 3] = ["range", "results", "blocks"];

pub fn names_range(said: &str) -> bool {
    let low = said.to_lowercase();
    RANGE_WORDS.iter().any(|w| low.contains(w))
}

pub fn log_blocks(method: &str, params: &Value) -> Option<(u64, u64)> {
    let Value::Arr(ps) = params else { return None };
    let at = |k: &str| ps.first().and_then(|f| f.member(k)).and_then(Value::as_str).and_then(|h| h.strip_prefix("0x")).and_then(|h| u64::from_str_radix(h, 16).ok());
    (method == "eth_getLogs").then_some(())?;
    Some((at("fromBlock")?, at("toBlock")?))
}

pub fn log_span(method: &str, params: &Value) -> Option<u64> {
    let Value::Arr(ps) = params else { return None };
    let at = |k: &str| ps.first().and_then(|f| f.member(k)).and_then(Value::as_str).and_then(|h| h.strip_prefix("0x")).and_then(|h| u64::from_str_radix(h, 16).ok());
    (method == "eth_getLogs").then_some(())?;
    let (from, to) = (at("fromBlock")?, at("toBlock")?);
    Some(to.saturating_sub(from).saturating_add(1))
}

pub fn log_to(method: &str, params: &Value) -> Option<u64> {
    let Value::Arr(ps) = params else { return None };
    (method == "eth_getLogs").then_some(())?;
    ps.first().and_then(|f| f.member("toBlock")).and_then(Value::as_str).and_then(|h| h.strip_prefix("0x")).and_then(|h| u64::from_str_radix(h, 16).ok())
}

pub fn block_asked(method: &str, params: &Value) -> Option<u64> {
    if method == "eth_getLogs" {
        return log_to(method, params);
    }
    let Value::Arr(ps) = params else { return None };
    (method == "eth_getBlockByNumber").then_some(())?;
    ps.first().and_then(Value::as_str).and_then(|h| h.strip_prefix("0x")).filter(|h| !h.is_empty() && h.len() <= 16).and_then(|h| u64::from_str_radix(h, 16).ok())
}

pub fn short_of(method: &str, params: &Value, head: u64) -> bool {
    block_asked(method, params).is_some_and(|to| head < to)
}

pub fn class_of(t: &Trouble) -> Class {
    let range = match t {
        Trouble::Node(e) => names_range(e),
        _ => false,
    };
    if crate::said::says_rate_limited(t) && !range {
        return Class::RateLimited;
    }
    match t {
        Trouble::Transport(_) if rpc::status_of(t).is_some_and(|s| (500..600).contains(&s)) => Class::ServerError,
        Trouble::Transport(rpc::Broke::Late { .. }) => Class::Timeout,
        _ => Class::Other,
    }
}

pub const CHAIN_ID: &str = "eth_chainId";

pub const AGAIN_AFTER: Duration = RATE_LIMITED[0];

pub fn answers_the_question(t: &Trouble) -> bool {
    use crate::said::Refusal;
    matches!(crate::said::refusal(t), Some(Refusal::Reverted | Refusal::Funds | Refusal::NonceUsed | Refusal::Pending | Refusal::Underpriced | Refusal::GasTooLow))
}

pub fn lacks_the_method(method: &str, t: &Trouble) -> bool {
    crate::said::refusal(t) == Some(crate::said::Refusal::NoMethod) && !(method == "eth_getLogs" && matches!(t, Trouble::Node(e) if names_range(e)))
}

pub fn refuses_the_question(t: &Trouble) -> bool {
    let Trouble::Node(e) = t else { return false };
    let code = crate::wire::parse(e.as_bytes()).and_then(|w| {
        w.member("code").and_then(|c| match &c.body {
            crate::wire::Body::Num(n) => n.parse::<i64>().ok(),
            _ => None,
        })
    });
    names_range(e) || code == Some(-32602)
}

pub fn asked_again(method: &str, t: &Trouble) -> bool {
    matches!(t, Trouble::Node(_)) && class_of(t) == Class::Other && !answers_the_question(t) && !lacks_the_method(method, t)
}
