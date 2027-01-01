use crate::rpc::{self, Trouble};
use crate::wire;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Refusal {
    Funds,
    NonceUsed,
    Pending,
    Underpriced,
    GasTooLow,
    Reverted,
    RateLimited,
    NoMethod,
    Auth,
    WrongChain,
    Coded(String),
    Other(String),
}

impl Refusal {
    pub fn about_the_call(&self) -> bool {
        matches!(self, Refusal::Funds | Refusal::NonceUsed | Refusal::Pending | Refusal::Underpriced | Refusal::GasTooLow | Refusal::Reverted | Refusal::Coded(_))
    }
}

const MARKS: [(&[&str], fn() -> Refusal); 10] = [
    (&["insufficient funds", "insufficient balance"], || Refusal::Funds),
    (&["nonce too low", "nonce has already been used", "nonce is too low", "already been used"], || Refusal::NonceUsed),
    (&["already known", "known transaction", "already imported", "already exists", "alreadyknown"], || Refusal::Pending),
    (&["underpriced", "fee cap less than block base fee", "max fee per gas less than block base fee", "less than block base fee", "fee too low"], || Refusal::Underpriced),
    (&["intrinsic gas too low", "gas too low", "gas limit too low"], || Refusal::GasTooLow),
    (&["execution reverted", "reverted"], || Refusal::Reverted),
    (&["rate limit", "too many requests", "limit exceeded", "request limit", "capacity exceeded", "throttled"], || Refusal::RateLimited),
    (&["method not found", "does not exist/is not available", "not supported", "unsupported method", "method not available"], || Refusal::NoMethod),
    (&["unauthorized", "authentication", "api key", "project id", "forbidden", "access denied", "invalid key"], || Refusal::Auth),
    (&["chain id", "chainid", "wrong chain", "invalid chain"], || Refusal::WrongChain),
];

pub fn refusal_of(err: &str) -> Refusal {
    if let Some(r) = marked(err) {
        return r;
    }
    let w = wire::parse(err.as_bytes());
    let code = match w.as_ref().and_then(|x| x.member("code")).map(|c| &c.body) {
        Some(wire::Body::Num(n)) => n,
        _ => return Refusal::Other(err.to_string()),
    };
    match code.parse::<i64>().ok() {
        Some(-32601) => Refusal::NoMethod,
        Some(-32005) => Refusal::RateLimited,
        Some(3) => Refusal::Reverted,
        _ if reverted(err).is_some() => Refusal::Reverted,
        _ => Refusal::Coded(err.to_string()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LackSaid {
    Words,
    Code,
}

pub fn lack_said(err: &str) -> Option<LackSaid> {
    match marked(err) {
        Some(Refusal::NoMethod) => Some(LackSaid::Words),
        Some(_) => None,
        None => (refusal_of(err) == Refusal::NoMethod).then_some(LackSaid::Code),
    }
}

fn marked(err: &str) -> Option<Refusal> {
    let w = wire::parse(err.as_bytes());
    let message = w.as_ref().and_then(|x| x.member("message")).and_then(|m| m.as_str()).unwrap_or(err).to_lowercase();
    MARKS.iter().find(|(marks, _)| marks.iter().any(|m| message.contains(m))).map(|(_, which)| which())
}

const NOT_THERE_YET: [&str; 3] = ["header not found", "unknown block", "block not found"];

pub fn block_not_there(t: &Trouble) -> bool {
    let Trouble::Node(err) = t else { return false };
    let w = wire::parse(err.as_bytes());
    let message = w.as_ref().and_then(|x| x.member("message")).and_then(|m| m.as_str()).unwrap_or(err).to_lowercase();
    NOT_THERE_YET.iter().any(|m| message.contains(m))
}

pub fn says_rate_limited(t: &Trouble) -> bool {
    match t {
        Trouble::Node(e) => marked(e) == Some(Refusal::RateLimited),
        Trouble::Transport(_) => rpc::status_of(t) == Some(429),
    }
}

pub fn refuses_the_call(t: &Trouble) -> bool {
    refusal(t).is_some_and(|r| r.about_the_call())
}

fn refusal_at(status: u16, said: &str) -> Refusal {
    match status {
        429 => Refusal::RateLimited,
        401 | 403 => Refusal::Auth,
        _ => Refusal::Other(said.to_string()),
    }
}

pub fn already_held(t: &Trouble) -> bool {
    refusal(t) == Some(Refusal::Pending)
}

pub fn refused_outright(t: &Trouble) -> bool {
    if rpc::status_of(t).is_some() {
        return false;
    }
    match refusal(t) {
        None | Some(Refusal::Pending | Refusal::NonceUsed) => false,
        Some(Refusal::Coded(said)) => !said.contains(INTERNAL),
        Some(r) => r.about_the_call(),
    }
}

const INTERNAL: &str = "-32603";

pub fn refusal(t: &Trouble) -> Option<Refusal> {
    match t {
        Trouble::Node(e) => Some(refusal_of(e)),
        Trouble::Transport(rpc::Broke::OtherChain { .. }) => Some(Refusal::WrongChain),
        Trouble::Transport(b) => rpc::status_of(t).map(|s| refusal_at(s, &b.evidence())),
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Reverted {
    Text(String),
    Panic(u64),
    Custom([u8; 4], usize),
    Silent,
    Unreadable(String),
}

pub const REASON_CAP: usize = 256;

const ERROR_STRING: [u8; 4] = [0x08, 0xc3, 0x79, 0xa0];

const PANIC: [u8; 4] = [0x4e, 0x48, 0x7b, 0x71];

pub fn reverted(err: &str) -> Option<Reverted> {
    let w = wire::parse(err.as_bytes())?;
    let data = w.member("data")?;
    let text = data.as_str().or_else(|| data.member("data").and_then(|d| d.as_str()))?;
    let bytes = zikaron::hexfmt::decode(text.trim())?;
    Some(reverted_of(&bytes))
}

pub fn reverted_of(b: &[u8]) -> Reverted {
    let hex = || zikaron::hexfmt::encode(b);
    if b.is_empty() {
        return Reverted::Silent;
    }
    if b.len() < 4 {
        return Reverted::Unreadable(hex());
    }
    let (selector, body) = ([b[0], b[1], b[2], b[3]], &b[4..]);
    let word = |at: usize| -> Option<u64> {
        let w = body.get(at..at.checked_add(32)?)?;
        w[..24].iter().all(|x| *x == 0).then(|| u64::from_be_bytes(w[24..].try_into().unwrap_or([0; 8])))
    };
    match selector {
        ERROR_STRING => {
            let text = (|| {
                let offset = usize::try_from(word(0)?).ok()?;
                let len = usize::try_from(word(offset)?).ok()?;
                let start = offset.checked_add(32)?;
                body.get(start..start.checked_add(len)?)
            })();
            match text {
                Some(t) => {
                    let said = String::from_utf8_lossy(t);
                    let mut kept: String = said.chars().take(REASON_CAP).flat_map(|c| if c.is_control() { c.escape_default().collect::<Vec<_>>() } else { vec![c] }).collect();
                    let n = said.chars().count();
                    if n > REASON_CAP {
                        kept.push_str(&format!("\u{2026} ({} more characters)", n - REASON_CAP));
                    }
                    Reverted::Text(kept)
                }
                None => Reverted::Unreadable(hex()),
            }
        }
        PANIC if body.len() == 32 => match word(0) {
            Some(code) => Reverted::Panic(code),
            None => Reverted::Unreadable(hex()),
        },
        PANIC => Reverted::Unreadable(hex()),
        _ => Reverted::Custom(selector, body.len()),
    }
}

pub const RATE_BACKOFF: [std::time::Duration; 2] = crate::patience::RATE_LIMITED;
