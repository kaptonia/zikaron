use zikaron::cryptox::keccak256 as keccak;
use zikaron_anchor::rlp;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub to: String,
    pub data: Vec<u8>,
}

#[derive(Clone, Copy, Debug)]
pub struct Fun {
    pub name: &'static str,
    pub sig: &'static str,
}

impl Fun {
    pub fn selector(&self) -> [u8; 4] {
        let h = keccak(self.sig.as_bytes());
        [h[0], h[1], h[2], h[3]]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Ev {
    pub name: &'static str,
    pub sig: &'static str,
    pub indexed: &'static [bool],
}

impl Ev {
    pub fn topic0(&self) -> [u8; 32] {
        keccak(self.sig.as_bytes())
    }
}

pub type R<T> = Result<T, String>;

pub fn hex_of(b: &[u8]) -> String {
    zikaron::hexfmt::encode(b)
}

fn hex20(s: &str) -> Option<[u8; 20]> {
    let b = s.strip_prefix("0x").unwrap_or(s);
    if b.len() != 40 || !b.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    zikaron::hexfmt::decode(&format!("0x{b}")).and_then(|v| v.try_into().ok())
}

pub fn addr_norm(what: &str, s: &str) -> R<String> {
    match hex20(s) {
        Some(_) => Ok(format!("0x{}", s.strip_prefix("0x").unwrap_or(s).to_ascii_lowercase())),
        None => Err(format!("{what} 要 0x 加四十位十六进制,给的是 {s:?}")),
    }
}

fn addr_of(what: &str, s: &str) -> R<[u8; 20]> {
    hex20(s).ok_or_else(|| format!("{what} 要 0x 加四十位十六进制,给的是 {s:?}"))
}

fn word_addr(a: [u8; 20]) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[12..].copy_from_slice(&a);
    w
}

fn word_len(n: usize) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[24..].copy_from_slice(&(n as u64).to_be_bytes());
    w
}

fn with_empty_bytes(words: &[[u8; 32]]) -> Vec<u8> {
    let mut d: Vec<u8> = Vec::with_capacity(32 * (words.len() + 2));
    for w in words {
        d.extend_from_slice(w);
    }
    d.extend_from_slice(&word_len(32 * (words.len() + 1)));
    d.extend_from_slice(&word_len(0));
    d
}

fn rlp_bytes(b: &[u8]) -> Vec<u8> {
    rlp::bytes(b)
}

fn rlp_list(items: &[Vec<u8>]) -> Vec<u8> {
    rlp::list(items)
}

fn rlp_uint(n: u64) -> Vec<u8> {
    rlp::quantity(n)
}

pub const BRIDGE_ETH: Fun = Fun { name: "bridgeETH", sig: "bridgeETH(uint32,bytes)" };
pub const TRANSACTION_DEPOSITED: Ev = Ev { name: "TransactionDeposited", sig: "TransactionDeposited(address,address,uint256,bytes)", indexed: &[true, true, true, false] };
pub const ETH_DEPOSIT_INITIATED: Ev = Ev { name: "ETHDepositInitiated", sig: "ETHDepositInitiated(address,address,uint256,bytes)", indexed: &[true, true, false, false] };
pub const BRIDGE_ERC20: Fun = Fun { name: "bridgeERC20", sig: "bridgeERC20(address,address,uint256,uint32,bytes)" };
pub const ERC20_DEPOSIT_INITIATED: Ev = Ev { name: "ERC20DepositInitiated", sig: "ERC20DepositInitiated(address,address,address,address,uint256,bytes)", indexed: &[true, true, true, false, false, false] };
pub const ETH_BRIDGE_FINALIZED: Ev = Ev { name: "ETHBridgeFinalized", sig: "ETHBridgeFinalized(address,address,uint256,bytes)", indexed: &[true, true, false, false] };
pub const ERC20_BRIDGE_FINALIZED: Ev = Ev { name: "ERC20BridgeFinalized", sig: "ERC20BridgeFinalized(address,address,address,address,uint256,bytes)", indexed: &[true, true, true, false, false, false] };

pub const DEPOSIT_ETH: Fun = Fun { name: "depositEth", sig: "depositEth()" };
pub const INBOX_MESSAGE_DELIVERED: Ev = Ev { name: "InboxMessageDelivered", sig: "InboxMessageDelivered(uint256,bytes)", indexed: &[true, false] };

const DEPOSIT_TX_TYPE: u8 = 0x7e;
const ARB_DEPOSIT_TX_TYPE: u8 = 0x64;
const ALIAS_OFFSET: [u8; 20] = [0x11, 0x11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x11, 0x11];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Op,
    Arb { chain: u64 },
}

pub fn deposit_eth(inbox: &str) -> R<Call> {
    Ok(Call { to: addr_norm("收件箱", inbox)?, data: DEPOSIT_ETH.selector().to_vec() })
}

pub fn bridge_eth(bridge: &str, min_gas: u32) -> R<Call> {
    let mut d = BRIDGE_ETH.selector().to_vec();
    let mut gas = [0u8; 32];
    gas[28..].copy_from_slice(&min_gas.to_be_bytes());
    d.extend_from_slice(&with_empty_bytes(&[gas]));
    Ok(Call { to: addr_norm("桥", bridge)?, data: d })
}

pub fn bridge_erc20(bridge: &str, local: &str, remote: &str, amount: &[u8; 32], min_gas: u32) -> R<Call> {
    let mut d = BRIDGE_ERC20.selector().to_vec();
    let mut gas = [0u8; 32];
    gas[28..].copy_from_slice(&min_gas.to_be_bytes());
    let (local, remote) = (addr_of("来链币", local)?, addr_of("去链币", remote)?);
    d.extend_from_slice(&with_empty_bytes(&[word_addr(local), word_addr(remote), *amount, gas]));
    Ok(Call { to: addr_norm("桥", bridge)?, data: d })
}

pub fn finalized_topic(native: bool) -> [u8; 32] {
    if native { ETH_BRIDGE_FINALIZED.topic0() } else { ERC20_BRIDGE_FINALIZED.topic0() }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Landed {
    pub block_hash: [u8; 32],
    pub log_index: u64,
    pub topics: Vec<[u8; 32]>,
    pub data: Vec<u8>,
}

pub fn arrival_hash(kind: Kind, l: &Landed) -> R<[u8; 32]> {
    match kind {
        Kind::Op => Ok(keccak(&op_deposit(l)?)),
        Kind::Arb { chain } => Ok(keccak(&arb_deposit(chain, l)?)),
    }
}

fn alias(a: &[u8]) -> [u8; 20] {
    let mut out = [0u8; 20];
    let mut carry = 0u16;
    for i in (0..20).rev() {
        let sum = u16::from(a[i]) + u16::from(ALIAS_OFFSET[i]) + carry;
        out[i] = (sum & 0xff) as u8;
        carry = sum >> 8;
    }
    out
}

fn arb_deposit(chain: u64, l: &Landed) -> R<Vec<u8>> {
    let bad = |why: &str| format!("InboxMessageDelivered 那一条{why}");
    if l.topics.len() != 2 || l.topics[0] != INBOX_MESSAGE_DELIVERED.topic0() {
        return Err(bad("不是存入的形"));
    }
    let word = |at: usize| -> R<usize> {
        let w = l.data.get(at..at + 32).ok_or_else(|| bad("数据太短"))?;
        if w[..24].iter().any(|x| *x != 0) {
            return Err(bad("数据的长度格过大"));
        }
        Ok(u64::from_be_bytes(w[24..].try_into().map_err(|_| bad("数据太短"))?) as usize)
    };
    let at = word(0)?;
    if word(at)? != 52 {
        return Err(bad("不是存 ETH 的消息"));
    }
    let msg = l.data.get(at + 32..at + 84).ok_or_else(|| bad("数据短于它自报的长度"))?;
    let (dest, value) = (&msg[..20], &msg[20..52]);
    let body = rlp_list(&[rlp_uint(chain), rlp_bytes(&l.topics[1]), rlp_bytes(&alias(dest)), rlp_bytes(dest), rlp_bytes(strip(value))]);
    let mut tx = vec![ARB_DEPOSIT_TX_TYPE];
    tx.extend_from_slice(&body);
    Ok(tx)
}

fn strip(b: &[u8]) -> &[u8] {
    let n = b.iter().take_while(|x| **x == 0).count();
    &b[n..]
}

fn op_deposit(l: &Landed) -> R<Vec<u8>> {
    let bad = |why: &str| format!("TransactionDeposited 那一条{why}");
    if l.topics.len() != 4 || l.topics[0] != TRANSACTION_DEPOSITED.topic0() {
        return Err(bad("不是存入的形"));
    }
    let word = |at: usize| -> R<usize> {
        let w = l.data.get(at..at + 32).ok_or_else(|| bad("数据太短"))?;
        if w[..24].iter().any(|x| *x != 0) {
            return Err(bad("数据的长度格过大"));
        }
        Ok(u64::from_be_bytes(w[24..].try_into().map_err(|_| bad("数据太短"))?) as usize)
    };
    let at = word(0)?;
    let len = word(at)?;
    let opaque = l.data.get(at + 32..at + 32 + len).ok_or_else(|| bad("数据短于它自报的长度"))?;
    if opaque.len() < 73 {
        return Err(bad("的 opaqueData 短于 73 字节"));
    }
    let (mint, value, gas, creation, data) = (&opaque[..32], &opaque[32..64], &opaque[64..72], opaque[72], &opaque[73..]);
    let mut seed = l.block_hash.to_vec();
    let mut idx = [0u8; 32];
    idx[24..].copy_from_slice(&l.log_index.to_be_bytes());
    seed.extend_from_slice(&idx);
    let mut domain = vec![0u8; 32];
    domain.extend_from_slice(&keccak(&seed));
    let source = keccak(&domain);
    let from = &l.topics[1][12..];
    let to: &[u8] = if creation != 0 { &[] } else { &l.topics[2][12..] };
    let body = rlp_list(&[rlp_bytes(&source), rlp_bytes(from), rlp_bytes(to), rlp_bytes(strip(mint)), rlp_bytes(strip(value)), rlp_bytes(strip(gas)), rlp_bytes(&[]), rlp_bytes(data)]);
    let mut tx = vec![DEPOSIT_TX_TYPE];
    tx.extend_from_slice(&body);
    Ok(tx)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h32(s: &str) -> [u8; 32] {
        zikaron::hexfmt::decode(s).unwrap().try_into().unwrap()
    }

    const BASE_DATA: &str = "0x0000000000000000000000000000000000000000000000000000000000000020000000000000000000000000000000000000000000000000000000000000020d0000000000000000000000000000000000000000000000007ce66c50e28400000000000000000000000000000000000000000000000000007ce66c50e2840000000000000007e17600d764ad0b000100000000000000000000000000000000000000000000000000000009f3330000000000000000000000003154cf16ccdb4c6d922629664174b904d80f2c3500000000000000000000000042000000000000000000000000000000000000100000000000000000000000000000000000000000000000007ce66c50e28400000000000000000000000000000000000000000000000000000000000000030d4000000000000000000000000000000000000000000000000000000000000000c000000000000000000000000000000000000000000000000000000000000000c41635f5fd000000000000000000000000a91c2397677b726e727befdd6bf047d03ee35db8000000000000000000000000a91c2397677b726e727befdd6bf047d03ee35db80000000000000000000000000000000000000000000000007ce66c50e28400000000000000000000000000000000000000000000000000000000000000000080000000000000000000000000000000000000000000000000000000000000000e73757065726272696467653130340000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";

    fn base_sample() -> Landed {
        Landed {
            block_hash: h32("0xb1390256224338dfea6760fc34f078b260be437078edcc67a5b75cb3d182a0f3"),
            log_index: 298,
            topics: vec![
                TRANSACTION_DEPOSITED.topic0(),
                h32("0x000000000000000000000000977f82a600a1414e583f7f13623f1ac5d58b1c0b"),
                h32("0x0000000000000000000000004200000000000000000000000000000000000007"),
                [0u8; 32],
            ],
            data: zikaron::hexfmt::decode(BASE_DATA).unwrap(),
        }
    }

    #[test]
    fn the_arrival_hash_of_a_real_deposit_is_the_one_the_target_chain_holds() {
        let got = arrival_hash(Kind::Op, &base_sample()).expect("computes");
        assert_eq!(hex_of(&got), "0xed4fb22ea826f64e0348f1c2d2d1998c42fa0e905c89dd2b8afb75f911205ba4", "victim: a person whose move is shown in flight forever, or shown arrived when it did not");
    }

    fn arb_sample() -> Landed {
        Landed {
            block_hash: h32("0xc1ce23b9293991cfdb3f9ae615cf335f643983b5e6f493f514d16d4ca1e4f28a"),
            log_index: 0x56,
            topics: vec![INBOX_MESSAGE_DELIVERED.topic0(), h32("0x0000000000000000000000000000000000000000000000000000000000286353")],
            data: zikaron::hexfmt::decode("0x00000000000000000000000000000000000000000000000000000000000000200000000000000000000000000000000000000000000000000000000000000034dedb0e722e69d7794cbae19bac32da650849490a000000000000000000000000000000000000000000000000181d6365f4111413000000000000000000000000").unwrap(),
        }
    }

    #[test]
    fn the_arrival_hash_of_a_real_arbitrum_deposit_is_the_one_arbitrum_holds() {
        let got = arrival_hash(Kind::Arb { chain: 42_161 }, &arb_sample()).expect("computes");
        assert_eq!(hex_of(&got), "0x7ff27baf433bee6b7d752e64bbdba34cdc39503920254720b300812ca789cc38", "victim: a person whose move to Arbitrum is shown in flight forever");
        assert_ne!(arrival_hash(Kind::Arb { chain: 1 }, &arb_sample()).unwrap(), got, "the chain number is in the hash");
        let mut l = arb_sample();
        l.topics[0] = TRANSACTION_DEPOSITED.topic0();
        assert!(arrival_hash(Kind::Arb { chain: 42_161 }, &l).is_err());
        let mut l = arb_sample();
        l.data[63] = 0x35;
        assert!(arrival_hash(Kind::Arb { chain: 42_161 }, &l).is_err(), "a message that is no ETH deposit is refused");
        let mut l = arb_sample();
        l.data.truncate(90);
        assert!(arrival_hash(Kind::Arb { chain: 42_161 }, &l).is_err());
        assert_eq!(hex_of(&alias(&[0xff; 20])), "0x1111000000000000000000000000000000001110", "the alias wraps round at 2^160");
        assert_eq!(hex_of(&deposit_eth("0x4Dbd4fc535Ac27206064B68FfCf827b0A60BAB3f").unwrap().data), "0x439370b1");
        assert_eq!(hex_of(&INBOX_MESSAGE_DELIVERED.topic0()), "0xff64905f73a67fb594e0f940a8075a860db489ad991e032f48c81123eb52d60b");
    }

    #[test]
    fn a_log_that_is_not_a_deposit_or_is_cut_short_is_refused_by_name() {
        let mut l = base_sample();
        l.topics[0] = ETH_DEPOSIT_INITIATED.topic0();
        assert!(arrival_hash(Kind::Op, &l).is_err());
        let mut l = base_sample();
        l.data.truncate(100);
        assert!(arrival_hash(Kind::Op, &l).is_err());
    }

    #[test]
    fn the_protocol_selectors_and_topics_are_the_ones_the_chain_answers_to() {
        assert_eq!(hex_of(&BRIDGE_ETH.selector()), "0x09fc8843");
        assert_eq!(hex_of(&TRANSACTION_DEPOSITED.topic0()), "0xb3813568d9991fc951961fcb4c784893574240a28925604d09fc577c55bb7c32");
        assert_eq!(hex_of(&ETH_DEPOSIT_INITIATED.topic0()), "0x35d79ab81f2b2017e19afb5c5571778877782d7a8786f5907f93b0f4702f4f23");
        assert_eq!(hex_of(&BRIDGE_ERC20.selector()), "0x87087623");
        assert_eq!(hex_of(&ERC20_DEPOSIT_INITIATED.topic0()), "0x718594027abd4eaed59f95162563e0cc6d0e8d5b86b1c7be8b1b0ac3343d0396");
        assert_eq!(hex_of(&ETH_BRIDGE_FINALIZED.topic0()), "0x31b2166ff604fc5672ea5df08a78081d2bc6d746cadce880747f3643d819e83d");
        assert_eq!(hex_of(&ERC20_BRIDGE_FINALIZED.topic0()), "0xd59c65b35445225835c83f50b6ede06a7be047d22e357073e250d9af537518cd");
        let t = bridge_erc20("0x99C9fc46f92E8a1c0deC1b1747d010903E884bE1", "0xdAC17F958D2ee523a2206206994597C13D831ec7", "0x94b008aA00579c1307B0EF2c499aD98a8ce58e58", &[1u8; 32], 200_000).expect("the call");
        assert_eq!(t.data.len(), 4 + 32 * 6);
        assert_eq!(t.data[4 + 32 * 3 + 28..4 + 32 * 4], 200_000u32.to_be_bytes());
        let c = bridge_eth("0x99C9fc46f92E8a1c0deC1b1747d010903E884bE1", 200_000).expect("the call");
        assert_eq!(c.data.len(), 4 + 32 * 3);
        assert_eq!(c.data[4 + 28..4 + 32], 200_000u32.to_be_bytes());
    }
}
