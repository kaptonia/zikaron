use crate::node;
use zikaron::json::Value;
use zikaron_anchor::rpc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gate {
    Agreed(usize),
    Single,
    Down(Vec<Miss>),
    Fingerprint,
}

impl Gate {
    pub fn admits(&self) -> bool {
        matches!(self, Gate::Agreed(_) | Gate::Single)
    }

    pub fn code(&self) -> &'static str {
        match self {
            Gate::Agreed(_) => "agreed",
            Gate::Single => "single",
            Gate::Down(_) => "down",
            Gate::Fingerprint => "fingerprint",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Miss {
    pub url: String,
    pub why: Why,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    NotAddress,
    Trouble(rpc::Trouble),
    OtherChain(String),
    NoCode,
}

fn code_at(url: &str, chain: u64, registry: &[u8; 20]) -> Result<Vec<u8>, Why> {
    let Some(mut ep) = node::endpoint_at(url) else { return Err(Why::NotAddress) };
    let served = zikaron_anchor::patience::ask(ep.as_mut(), "eth_chainId", &Value::Arr(Vec::new())).map_err(Why::Trouble)?;
    if !zikaron_anchor::scan::endpoint_serves(&served, chain) {
        return Err(Why::OtherChain(served.as_str().unwrap_or("?").to_string()));
    }
    let params = Value::Arr(vec![Value::Str(zikaron::hexfmt::encode(registry)), Value::Str("latest".to_string())]);
    let code = zikaron_anchor::patience::ask(ep.as_mut(), "eth_getCode", &params).map_err(Why::Trouble)?;
    code.as_str().and_then(zikaron::hexfmt::decode).ok_or(Why::NoCode)
}

pub fn gate(chain: u64, registry: &[u8; 20], nodes: &[String], pinned: &str) -> Gate {
    gate_counted(chain, registry, nodes, pinned).0
}

fn read(chain: u64, registry: &[u8; 20], nodes: &[String], pinned: &str) -> Vec<(String, Result<Option<String>, Why>)> {
    let (reg, pin) = (*registry, pinned.to_string());
    zikaron_anchor::endpoints::until_enough(
        nodes.to_vec(),
        move |url| (url.clone(), code_at(&url, chain, &reg).map(|bytes| (!bytes.is_empty()).then(|| zikaron::hexfmt::encode(&zikaron::cryptox::keccak256(&bytes))))),
        || (String::new(), Err(Why::Trouble(rpc::Trouble::Transport(rpc::Broke::Short)))),
        |slots: &[Option<(String, Result<Option<String>, Why>)>]| {
            slots.iter().flatten().any(|(_, h)| matches!(h, Ok(Some(h)) if *h != pin))
                || zikaron_anchor::endpoints::distinct_places(slots.iter().flatten().filter(|(_, h)| matches!(h, Ok(Some(h)) if *h == pin)).map(|(u, _)| u.as_str())) >= 2
        },
        |(_, h): &(String, Result<Option<String>, Why>)| h.is_ok(),
    )
    .into_iter()
    .flatten()
    .collect()
}

pub fn gate_counted(chain: u64, registry: &[u8; 20], nodes: &[String], pinned: &str) -> (Gate, Vec<String>) {
    let mut counted: Vec<String> = Vec::new();
    let mut empty = 0usize;
    let mut misses: Vec<Miss> = Vec::new();
    for (url, got) in read(chain, registry, nodes, pinned) {
        match got {
            Ok(Some(hash)) if hash != pinned => return (Gate::Fingerprint, Vec::new()),
            Ok(Some(_)) => counted.push(url),
            Ok(None) => {
                empty += 1;
                misses.push(Miss { url, why: Why::NoCode });
            }
            Err(why) => misses.push(Miss { url, why }),
        }
    }
    let gate = match zikaron_anchor::endpoints::distinct_places(counted.iter().map(String::as_str)) {
        0 if empty > 0 && empty == misses.len() => Gate::Fingerprint,
        0 => Gate::Down(misses),
        1 => Gate::Single,
        n => Gate::Agreed(n),
    };
    (gate, counted)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Checked {
    Pass(usize),
    NoContract,
    NotPinned,
    OtherChain(String),
    Down(Vec<Miss>),
}

impl Checked {
    pub fn passed(&self) -> bool {
        matches!(self, Checked::Pass(_))
    }
}

pub fn check(chain: u64, at: &[u8; 20], nodes: &[String], pinned: &str) -> Checked {
    let got = read(chain, at, nodes, pinned);
    if got.iter().any(|(_, h)| matches!(h, Ok(Some(h)) if h != pinned)) {
        return Checked::NotPinned;
    }
    let pass = zikaron_anchor::endpoints::distinct_places(got.iter().filter(|(_, h)| matches!(h, Ok(Some(_)))).map(|(u, _)| u.as_str()));
    if pass > 0 {
        return Checked::Pass(pass);
    }
    if got.iter().any(|(_, h)| matches!(h, Ok(None) | Err(Why::NoCode))) {
        return Checked::NoContract;
    }
    if let Some(said) = got.iter().find_map(|(_, h)| match h {
        Err(Why::OtherChain(s)) => Some(s.clone()),
        _ => None,
    }) {
        return Checked::OtherChain(said);
    }
    Checked::Down(got.into_iter().filter_map(|(url, h)| h.err().map(|why| Miss { url, why })).collect())
}
