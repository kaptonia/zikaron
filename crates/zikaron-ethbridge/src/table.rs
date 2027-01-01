#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BridgeKind {
    Op,
    Arb,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bridge {
    pub kind: BridgeKind,
    pub send: &'static str,
    pub log: &'static str,
    pub arrive: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EthLane {
    pub from: u64,
    pub to: u64,
    pub bridge: Bridge,
    pub expect_secs: u64,
}

pub const OP_DEPOSIT: Bridge = Bridge { kind: BridgeKind::Op, send: "0x99C9fc46f92E8a1c0deC1b1747d010903E884bE1", log: "0xbEb5Fc579115071764c7423A4f12eDde41f106Ed", arrive: Some(L2_BRIDGE) };
pub const BASE_DEPOSIT: Bridge = Bridge { kind: BridgeKind::Op, send: "0x3154Cf16ccdb4C6d922629664174b904d80F2C35", log: "0x49048044D57e1C92A77f79988d21Fa8fAF74E97e", arrive: Some(L2_BRIDGE) };
pub const ARB_DEPOSIT: Bridge = Bridge { kind: BridgeKind::Arb, send: "0x4Dbd4fc535Ac27206064B68FfCf827b0A60BAB3f", log: "0x4Dbd4fc535Ac27206064B68FfCf827b0A60BAB3f", arrive: None };
pub const OP_SEPOLIA_DEPOSIT: Bridge = Bridge { kind: BridgeKind::Op, send: "0xFBb0621E0B23b5478B630BD55a5f21f67730B0F1", log: "0x16Fc5058F25648194471939df75CF27A2fdC48BC", arrive: Some(L2_BRIDGE) };
pub const BASE_SEPOLIA_DEPOSIT: Bridge = Bridge { kind: BridgeKind::Op, send: "0xfd0Bf71F60660E2f608ed56e1659C450eB113120", log: "0x49f53e41452C74589E85cA1677426Ba426459e85", arrive: Some(L2_BRIDGE) };
pub const L2_BRIDGE: &str = "0x4200000000000000000000000000000000000010";

pub const TO_OP: EthLane = EthLane { from: 1, to: 10, bridge: OP_DEPOSIT, expect_secs: 1_800 };
pub const TO_BASE: EthLane = EthLane { from: 1, to: 8453, bridge: BASE_DEPOSIT, expect_secs: 1_800 };
pub const TO_ARBITRUM: EthLane = EthLane { from: 1, to: 42_161, bridge: ARB_DEPOSIT, expect_secs: 3_600 };
pub const TO_OP_SEPOLIA: EthLane = EthLane { from: 11_155_111, to: 11_155_420, bridge: OP_SEPOLIA_DEPOSIT, expect_secs: 1_800 };
pub const TO_BASE_SEPOLIA: EthLane = EthLane { from: 11_155_111, to: 84_532, bridge: BASE_SEPOLIA_DEPOSIT, expect_secs: 1_800 };

pub const LANES: [EthLane; 5] = [TO_OP, TO_BASE, TO_ARBITRUM, TO_OP_SEPOLIA, TO_BASE_SEPOLIA];

pub const DEPOSIT_MIN_GAS: u32 = 200_000;

pub const FLOW_SCAN_SECS: u64 = 86_400;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WithdrawLane {
    pub from: u64,
    pub to: u64,
    pub portal: &'static str,
    pub passer: &'static str,
    pub l2_bridge: &'static str,
    pub tokens: &'static [&'static str],
}

pub const L2_PASSER: &str = "0x4200000000000000000000000000000000000016";
pub const OP_OLD_USDT: &str = "0x94b008aA00579c1307B0EF2c499aD98a8ce58e58";
pub const BASE_USDT: &str = "0xfde4C96c8593536E31F229EA8f37b2ADa2699bb2";

pub const OP_WITHDRAW: WithdrawLane = WithdrawLane { from: 10, to: 1, portal: "0xbEb5Fc579115071764c7423A4f12eDde41f106Ed", passer: L2_PASSER, l2_bridge: L2_BRIDGE, tokens: &[OP_OLD_USDT] };
pub const BASE_WITHDRAW: WithdrawLane = WithdrawLane { from: 8453, to: 1, portal: "0x49048044D57e1C92A77f79988d21Fa8fAF74E97e", passer: L2_PASSER, l2_bridge: L2_BRIDGE, tokens: &[BASE_USDT] };

pub const WITHDRAW_LANES: [WithdrawLane; 2] = [OP_WITHDRAW, BASE_WITHDRAW];

impl WithdrawLane {
    pub fn takes(&self, token: &str) -> bool {
        self.tokens.iter().any(|t| t.eq_ignore_ascii_case(token.trim()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameShape {
    Block,
    SuperTime,
    SequenceBlock,
}

pub const GAME_SHAPES: [(u32, GameShape); 12] = [
    (0, GameShape::Block),
    (1, GameShape::Block),
    (2, GameShape::Block),
    (3, GameShape::Block),
    (6, GameShape::Block),
    (8, GameShape::Block),
    (10, GameShape::Block),
    (4, GameShape::SuperTime),
    (5, GameShape::SuperTime),
    (7, GameShape::SuperTime),
    (9, GameShape::SuperTime),
    (621, GameShape::SequenceBlock),
];

pub fn game_shape(game_type: u32) -> Option<GameShape> {
    GAME_SHAPES.iter().find(|(t, _)| *t == game_type).map(|(_, s)| *s)
}

pub fn withdraw_lane(from: u64, to: u64) -> Option<WithdrawLane> {
    WITHDRAW_LANES.iter().copied().find(|l| l.from == from && l.to == to)
}

pub fn withdraw_targets(from: u64) -> Vec<u64> {
    WITHDRAW_LANES.iter().filter(|l| l.from == from).map(|l| l.to).collect()
}

pub const STEP_INITIATE: &str = "initiate";
pub const STEP_PROVE: &str = "prove";
pub const STEP_FINALIZE: &str = "finalize";
pub const KEEP_HASH: &str = "withdrawalHash";
pub const KEEP_NONCE: &str = "wNonce";
pub const KEEP_SENDER: &str = "wSender";
pub const KEEP_TARGET: &str = "wTarget";
pub const KEEP_VALUE: &str = "wValue";
pub const KEEP_GAS: &str = "wGas";
pub const KEEP_DATA: &str = "wData";
pub const KEEP_L2_BLOCK: &str = "l2Block";
pub const KEEP_L2_TIME: &str = "l2Time";
pub const KEEP_GAME: &str = "game";
pub const KEEP_GAME_INDEX: &str = "gameIndex";
pub const KEEP_PROVEN_AT: &str = "provenAt";
pub const KEEP_PROVABLE_AT: &str = "provableAt";
pub const WITHDRAW_MIN_GAS: u32 = 100_000;
pub const PROVE_GAS: u64 = 500_000;
pub const FINALIZE_GAS: u64 = 500_000;

pub fn withdraw<X>(id: &str, kind: &str, from: u64, to: u64, me: &str, coin: &str, amount: &str, now: u64) -> Flow<X> {
    let step = |n: &str, chain: u64, state: &str| FlowStep { step: n.into(), chain, state: state.into(), tx: String::new() };
    Flow {
        id: id.to_string(),
        kind: kind.to_string(),
        from,
        to,
        coin: coin.to_ascii_lowercase(),
        amount: amount.to_string(),
        key: me.to_ascii_lowercase(),
        steps: vec![step(STEP_INITIATE, from, SIGNING), step(STEP_PROVE, to, ""), step(STEP_FINALIZE, to, "")],
        keep: Vec::new(),
        next_at: None,
        hands: false,
        began: now,
        handed: false,
        extra: Vec::new(),
    }
}

pub fn lane(from: u64, to: u64) -> Option<EthLane> {
    if from == to {
        return None;
    }
    LANES.iter().copied().find(|l| l.from == from && l.to == to)
}

pub fn targets(from: u64) -> Vec<u64> {
    LANES.iter().filter(|l| l.from == from).map(|l| l.to).collect()
}

pub const KIND: &str = "eth-deposit";
pub const KIND_ETH_WITHDRAW: &str = "eth-withdraw";
pub const KIND_TOKEN_WITHDRAW: &str = "token-withdraw";
pub const COIN_NATIVE: &str = "native";
pub const STEP_DEPOSIT: &str = "deposit";
pub const STEP_ARRIVE: &str = "arrive";
pub const SIGNING: &str = "signing";
pub const SENT: &str = "sent";
pub const LANDED: &str = "landed";
pub const FAILED: &str = "failed";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FlowStep {
    pub step: String,
    pub chain: u64,
    pub state: String,
    pub tx: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flow<X> {
    pub id: String,
    pub kind: String,
    pub from: u64,
    pub to: u64,
    pub coin: String,
    pub amount: String,
    pub key: String,
    pub steps: Vec<FlowStep>,
    pub keep: Vec<(String, String)>,
    pub next_at: Option<u64>,
    pub hands: bool,
    pub began: u64,
    pub handed: bool,
    pub extra: Vec<(String, X)>,
}

impl<X> Default for Flow<X> {
    fn default() -> Self {
        Flow { id: String::new(), kind: String::new(), from: 0, to: 0, coin: String::new(), amount: String::new(), key: String::new(), steps: Vec::new(), keep: Vec::new(), next_at: None, hands: false, began: 0, handed: false, extra: Vec::new() }
    }
}

impl<X> Flow<X> {
    pub fn kept(&self, k: &str) -> Option<&str> {
        self.keep.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
    }

    pub fn put(&mut self, k: &str, v: &str) {
        match self.keep.binary_search_by(|(n, _)| n.as_str().cmp(k)) {
            Ok(i) => self.keep[i].1 = v.to_string(),
            Err(i) => self.keep.insert(i, (k.to_string(), v.to_string())),
        }
    }

    pub fn touches(&self, chain: u64) -> bool {
        self.from == chain || self.to == chain
    }
}

pub fn deposit<X>(id: &str, from: u64, to: u64, me: &str, amount: &str, now: u64) -> Flow<X> {
    Flow {
        id: id.to_string(),
        kind: KIND.to_string(),
        from,
        to,
        coin: COIN_NATIVE.to_string(),
        amount: amount.to_string(),
        key: me.to_ascii_lowercase(),
        steps: vec![FlowStep { step: STEP_DEPOSIT.into(), chain: from, state: SIGNING.into(), tx: String::new() }, FlowStep { step: STEP_ARRIVE.into(), chain: to, state: String::new(), tx: String::new() }],
        keep: Vec::new(),
        next_at: None,
        hands: false,
        began: now,
        handed: false,
        extra: Vec::new(),
    }
}

pub fn step<'a, X>(f: &'a Flow<X>, name: &str) -> Option<&'a FlowStep> {
    f.steps.iter().find(|s| s.step == name)
}

pub fn step_mut<'a, X>(f: &'a mut Flow<X>, name: &str) -> &'a mut FlowStep {
    if let Some(i) = f.steps.iter().position(|s| s.step == name) {
        return &mut f.steps[i];
    }
    f.steps.push(FlowStep { step: name.to_string(), ..FlowStep::default() });
    let last = f.steps.len() - 1;
    &mut f.steps[last]
}

pub fn step_sent<X>(f: &mut Flow<X>, name: &str, tx: &str) {
    let s = step_mut(f, name);
    s.tx = tx.to_ascii_lowercase();
    s.state = SENT.into();
}

pub fn step_landed<X>(f: &mut Flow<X>, name: &str, ok: bool) {
    step_mut(f, name).state = if ok { LANDED } else { FAILED }.into();
}

pub fn sent<X>(f: &mut Flow<X>, tx: &str) {
    if let Some(s) = f.steps.iter_mut().find(|s| s.step == STEP_DEPOSIT) {
        s.tx = tx.to_ascii_lowercase();
        if s.state == SIGNING {
            s.state = SENT.into();
        }
    }
}

pub fn in_flight_between<X>(flows: &[Flow<X>], from: u64, to: u64, kind: &str) -> bool {
    flows.iter().any(|f| !f.handed && f.kind == kind && f.from == from && f.to == to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_eth_lane_starts_and_ends_on_two_chains_and_is_found_by_its_two_ends_only() {
        for l in LANES {
            assert_ne!(l.from, l.to);
            assert_eq!(lane(l.from, l.to), Some(l), "victim: a deposit sent down a lane the table does not answer for");
            assert_eq!(lane(l.to, l.from), None, "no lane runs back: a withdrawal is never offered");
            assert!(l.expect_secs > 0);
        }
        assert_eq!(lane(1, 1), None);
        assert_eq!(targets(1), vec![10, 8453, 42_161]);
        assert_eq!(targets(11_155_111), vec![11_155_420, 84_532], "the test net lanes go to OP Sepolia and Base Sepolia, as mainnet's go to OP and Base");
        let (op, base) = (lane(11_155_111, 11_155_420).expect("OP Sepolia"), lane(11_155_111, 84_532).expect("Base Sepolia"));
        assert!(!op.bridge.send.eq_ignore_ascii_case(base.bridge.send) && !op.bridge.log.eq_ignore_ascii_case(base.bridge.log), "victim: one who moves test ETH to Base Sepolia and finds it sent through the OP Sepolia bridge");
    }

    #[test]
    fn a_deposit_record_starts_signing_and_moves_to_sent_only_once_its_hash_is_known() {
        let mut f: Flow<()> = deposit("f1", 1, 10, "0xAB", "5", 7);
        assert_eq!((f.kind.as_str(), f.coin.as_str(), f.key.as_str(), f.began), (KIND, COIN_NATIVE, "0xab", 7));
        assert_eq!(step(&f, STEP_DEPOSIT).map(|s| (s.chain, s.state.as_str())), Some((1, SIGNING)));
        assert_eq!(step(&f, STEP_ARRIVE).map(|s| s.chain), Some(10));
        sent(&mut f, "0xAA");
        assert_eq!(step(&f, STEP_DEPOSIT).map(|s| (s.state.as_str(), s.tx.as_str())), Some((SENT, "0xaa")));
        step_landed(&mut f, STEP_DEPOSIT, true);
        sent(&mut f, "0xbb");
        assert_eq!(step(&f, STEP_DEPOSIT).map(|s| s.state.as_str()), Some(LANDED), "victim: a landed deposit shown as sent again");
        assert!(in_flight_between(&[f.clone()], 1, 10, KIND));
        f.handed = true;
        assert!(!in_flight_between(&[f], 1, 10, KIND), "a record handed on to the next key is not in flight here");
    }

    #[test]
    fn a_kept_member_is_replaced_in_place_and_the_list_stays_sorted() {
        let mut f: Flow<()> = Flow::default();
        f.put("b", "1");
        f.put("a", "2");
        f.put("b", "3");
        assert_eq!(f.keep, vec![("a".to_string(), "2".to_string()), ("b".to_string(), "3".to_string())]);
        assert_eq!(f.kept("b"), Some("3"));
        assert!(Flow::<()> { from: 1, to: 10, ..Flow::default() }.touches(10));
    }
}
