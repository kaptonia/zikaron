use crate::wire::{self, Body, W};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Trouble {
    Node(String),
    Transport(Broke),
}

#[derive(Clone, PartialEq, Eq)]
pub enum Broke {
    Late { node: String, deadline: std::time::Duration },
    Overlong { node: String, max: usize },
    Status { node: String, code: u16 },
    NotJson,
    Shapeless { node: String },
    Said(String),
    Short,
    Unread { method: String },
    NoEndpoint,
    EchoNotOurs,
    HeadBehind { node: String, block: u64 },
    ReceiptNotKept { node: String, block: u64 },
    OtherChain { node: String, serves: u64, chain: u64 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProofGap {
    HeaderUnbuilt,
    HeaderHash,
    AccountProof,
}

impl Broke {
    pub fn evidence(&self) -> String {
        match self {
            Broke::Late { node, deadline } => format!("TIMEOUT {node} {}ms", deadline.as_millis()),
            Broke::Overlong { node, max } => format!("OVERSIZE {node} {max}"),
            Broke::Status { node, code } => format!("HTTP_{code} {node}"),
            Broke::NotJson => "NOT_JSON".to_string(),
            Broke::Shapeless { node } => format!("NOT_AN_ANSWER {node}"),
            Broke::Said(x) => x.clone(),
            Broke::Short => "SHORT".to_string(),
            Broke::Unread { method } => format!("UNREAD {method}"),
            Broke::NoEndpoint => "NO_ENDPOINT".to_string(),
            Broke::EchoNotOurs => "ECHO_NOT_OURS".to_string(),
            Broke::HeadBehind { node, block } => format!("HEAD_NOT_YET {node} {block}"),
            Broke::ReceiptNotKept { node, block } => format!("NO_RECEIPT {node} {block}"),
            Broke::OtherChain { node, serves, chain } => format!("OTHER_CHAIN {node} {serves} {chain}"),
        }
    }
}

impl std::fmt::Debug for Broke {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.evidence())
    }
}

pub fn late(url: &str, deadline: std::time::Duration) -> Trouble {
    Trouble::Transport(Broke::Late { node: crate::address::sayable(url), deadline })
}

pub fn overlong(url: &str, max: usize) -> Trouble {
    Trouble::Transport(Broke::Overlong { node: crate::address::sayable(url), max })
}

pub fn status(url: &str, code: u16) -> Trouble {
    Trouble::Transport(Broke::Status { node: crate::address::sayable(url), code })
}

pub fn status_of(t: &Trouble) -> Option<u16> {
    match t {
        Trouble::Transport(Broke::Status { code, .. }) => Some(*code),
        _ => None,
    }
}

pub fn shapeless(url: &str) -> Trouble {
    Trouble::Transport(Broke::Shapeless { node: crate::address::sayable(url) })
}

pub const BROADCAST: &str = "eth_sendRawTransaction";

pub const GET_LOGS: &str = "eth_getLogs";

fn node_word(v: &W, id: u64) -> Option<Result<W, Trouble>> {
    if !matches!(v.body, Body::Obj(_)) {
        return None;
    }
    let ours = v.member("id").and_then(|i| i.as_u64()) == Some(id);
    let unread = v.member("id").is_none_or(|i| i.is_null());
    let error = v.member("error").filter(|e| !e.is_null());
    match (v.member("result"), error) {
        (Some(r), None) if ours => Some(Ok(r.clone())),
        (None, Some(e)) if ours || unread => Some(Err(Trouble::Node(wire::write(e)))),
        _ => None,
    }
}

pub fn read_answer(url: &str, id: u64, status_said: u16, body: &[u8]) -> Result<W, Trouble> {
    let v = wire::parse(body);
    if let Some(said) = v.as_ref().and_then(|v| node_word(v, id)) {
        return said;
    }
    match (status_said, v) {
        (s, _) if !(200..300).contains(&s) => Err(status(url, s)),
        (_, None) => Err(Trouble::Transport(Broke::NotJson)),
        (_, Some(_)) => Err(shapeless(url)),
    }
}
