use crate::rpc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Code {
    NoEndpoint,
    SettingsShape,
    Unreachable,
    Disagree,
    ChainShape,
    WrongChain,
    InsufficientFunds,
    NonceUsed,
    AlreadyPending,
    Underpriced,
    GasTooLow,
    ContractRefused,
    RateLimited,
    MethodMissing,
    NodeAuth,
    NodeRefused,
    NodeTimeout,
    AnswerTooLong,
    AnswerNotJson,
    GasRefused,
}

impl Code {
    pub const ALL: [Code; 20] = [
        Code::NoEndpoint,
        Code::SettingsShape,
        Code::Unreachable,
        Code::Disagree,
        Code::ChainShape,
        Code::WrongChain,
        Code::InsufficientFunds,
        Code::NonceUsed,
        Code::AlreadyPending,
        Code::Underpriced,
        Code::GasTooLow,
        Code::ContractRefused,
        Code::RateLimited,
        Code::MethodMissing,
        Code::NodeAuth,
        Code::NodeRefused,
        Code::NodeTimeout,
        Code::AnswerTooLong,
        Code::AnswerNotJson,
        Code::GasRefused,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Code::NoEndpoint => "NO_ENDPOINT",
            Code::SettingsShape => "SETTINGS_SHAPE",
            Code::Unreachable => "UNREACHABLE",
            Code::Disagree => "DISAGREE",
            Code::ChainShape => "CHAIN_SHAPE",
            Code::WrongChain => "WRONG_CHAIN",
            Code::InsufficientFunds => "INSUFFICIENT_FUNDS",
            Code::NonceUsed => "NONCE_USED",
            Code::AlreadyPending => "ALREADY_PENDING",
            Code::Underpriced => "UNDERPRICED",
            Code::GasTooLow => "GAS_TOO_LOW",
            Code::ContractRefused => "CONTRACT_REFUSED",
            Code::RateLimited => "RATE_LIMITED",
            Code::MethodMissing => "METHOD_MISSING",
            Code::NodeAuth => "NODE_AUTH",
            Code::NodeRefused => "NODE_REFUSED",
            Code::NodeTimeout => "NODE_TIMEOUT",
            Code::AnswerTooLong => "ANSWER_TOO_LONG",
            Code::AnswerNotJson => "ANSWER_NOT_JSON",
            Code::GasRefused => "GAS_REFUSED",
        }
    }

    pub const NETWORK: [Code; 12] = [
        Code::Unreachable,
        Code::NoEndpoint,
        Code::Disagree,
        Code::ChainShape,
        Code::NodeTimeout,
        Code::AnswerTooLong,
        Code::AnswerNotJson,
        Code::RateLimited,
        Code::MethodMissing,
        Code::NodeAuth,
        Code::WrongChain,
        Code::NodeRefused,
    ];
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Why {
    Text(String),
    Each(Vec<Why>),
    Node { node: String, trouble: rpc::Trouble },
    Unreadable { node: String },
    Differs { node: String },
    Scheme { node: String },
    Port { node: String },
    NotAddress { node: String },
    NoHeadNode { chain: u64 },
    NoTimeNode { chain: u64 },
    NotHeight { node: String, text: String },
    Behind { node: String, lag: u64, high: u64 },
    NoTime { node: String },
    NotYetAt { has: String, not_yet: String },
    Differ { count: usize, sources: String },
    WrongChainNode { node: String, serves: u64, chain: u64 },
    BalanceNotText(String),
    BalanceNotQty(String),
    GasNotText(String),
    GasNotQty(String),
    NoNodes,
    NonceUnread { node: String },
}

#[derive(Clone, PartialEq, Debug)]
pub struct Trouble {
    pub code: Code,
    pub why: Why,
}

impl Trouble {
    pub fn new(code: Code, why: Why) -> Trouble {
        Trouble { code, why }
    }

    pub fn text(code: Code, text: impl Into<String>) -> Trouble {
        Trouble::new(code, Why::Text(text.into()))
    }

    pub fn retold(mut self, why: Why) -> Trouble {
        self.why = why;
        self
    }

    pub fn network(&self) -> bool {
        Code::NETWORK.contains(&self.code)
    }
}

pub fn said(w: &Why) -> String {
    match w {
        Why::Text(t) => t.clone(),
        Why::Each(all) => all.iter().map(said).collect::<Vec<_>>().join("; "),
        Why::Node { node, trouble } => format!("{node}: {trouble:?}"),
        Why::Unreadable { node } => format!("{node}: answer unreadable"),
        Why::Differs { node } => format!("{node}: answered otherwise, not counted"),
        Why::Scheme { node } => format!("{node}: not http or https"),
        Why::Port { node } => format!("{node}: port not 0-65535"),
        Why::NotAddress { node } => format!("{node}: not an address"),
        Why::NoHeadNode { chain } => format!("{chain}: no node for the head"),
        Why::NoTimeNode { chain } => format!("{chain}: no node for the time"),
        Why::NotHeight { node, text } => format!("{node}: height {text}"),
        Why::Behind { node, lag, high } => format!("{node}: {lag} blocks behind {high}"),
        Why::NoTime { node } => format!("{node}: block without time or number"),
        Why::NotYetAt { has, not_yet } => format!("at {has}; not yet at {not_yet}"),
        Why::Differ { count, sources } => format!("{count} differ: {sources}"),
        Why::WrongChainNode { node, serves, chain } => format!("{node}: chain {serves}, not {chain}"),
        Why::BalanceNotText(x) | Why::BalanceNotQty(x) => format!("eth_getBalance: {x}"),
        Why::GasNotText(x) | Why::GasNotQty(x) => format!("eth_estimateGas: {x}"),
        Why::NoNodes => "no nodes".to_string(),
        Why::NonceUnread { node } => format!("{node}: nonce unreadable"),
    }
}

pub fn with_left(t: Trouble, left: &[Why]) -> Trouble {
    if left.is_empty() {
        return t;
    }
    let mut all = match t.why.clone() {
        Why::Each(xs) => xs,
        other => vec![other],
    };
    all.extend(left.iter().cloned());
    t.retold(Why::Each(all))
}
