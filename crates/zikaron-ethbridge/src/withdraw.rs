use zikaron::cryptox::keccak256 as keccak;
use zikaron_anchor::rlp;

use crate::abi::{self, Call, Ev, Fun};
use crate::host::{Log, Said};
use crate::table::{GameShape, WithdrawLane};

pub const INITIATE: Fun = Fun { name: "initiateWithdrawal", sig: "initiateWithdrawal(address,uint256,bytes)" };
pub const L2_WITHDRAW: Fun = Fun { name: "withdraw", sig: "withdraw(address,uint256,uint32,bytes)" };
pub const PROVE: Fun = Fun { name: "proveWithdrawalTransaction", sig: "proveWithdrawalTransaction((uint256,address,address,uint256,uint256,bytes),uint256,(bytes32,bytes32,bytes32,bytes32),bytes[])" };
pub const FINALIZE: Fun = Fun { name: "finalizeWithdrawalTransaction", sig: "finalizeWithdrawalTransaction((uint256,address,address,uint256,uint256,bytes))" };
pub const FINALIZE_EXTERNAL: Fun = Fun { name: "finalizeWithdrawalTransactionExternalProof", sig: "finalizeWithdrawalTransactionExternalProof((uint256,address,address,uint256,uint256,bytes),address)" };
pub const WITHDRAWAL_INITIATED: Ev = Ev { name: "WithdrawalInitiated", sig: "WithdrawalInitiated(address,address,address,address,uint256,bytes)", indexed: &[true, true, true, false, false, false] };
pub const MESSAGE_PASSED: Ev = Ev { name: "MessagePassed", sig: "MessagePassed(uint256,address,address,uint256,uint256,bytes,bytes32)", indexed: &[true, true, true, false, false, false, false] };

pub const FACTORY: Fun = Fun { name: "disputeGameFactory", sig: "disputeGameFactory()" };
pub const GAME_TYPE: Fun = Fun { name: "respectedGameType", sig: "respectedGameType()" };
pub const MATURITY: Fun = Fun { name: "proofMaturityDelaySeconds", sig: "proofMaturityDelaySeconds()" };
pub const FINALITY: Fun = Fun { name: "disputeGameFinalityDelaySeconds", sig: "disputeGameFinalityDelaySeconds()" };
pub const REGISTRY: Fun = Fun { name: "anchorStateRegistry", sig: "anchorStateRegistry()" };
pub const PAUSED: Fun = Fun { name: "paused", sig: "paused()" };
pub const PROVEN: Fun = Fun { name: "provenWithdrawals", sig: "provenWithdrawals(bytes32,address)" };
pub const FINALIZED: Fun = Fun { name: "finalizedWithdrawals", sig: "finalizedWithdrawals(bytes32)" };
pub const CHECK: Fun = Fun { name: "checkWithdrawal", sig: "checkWithdrawal(bytes32,address)" };
pub const GAME_COUNT: Fun = Fun { name: "gameCount", sig: "gameCount()" };
pub const GAME_AT: Fun = Fun { name: "gameAtIndex", sig: "gameAtIndex(uint256)" };
pub const STATUS: Fun = Fun { name: "status", sig: "status()" };
pub const L2_BLOCK: Fun = Fun { name: "l2BlockNumber", sig: "l2BlockNumber()" };
pub const ROOT: Fun = Fun { name: "rootClaim", sig: "rootClaim()" };
pub const L2_SEQUENCE: Fun = Fun { name: "l2SequenceNumber", sig: "l2SequenceNumber()" };
pub const ROOT_OF_CHAIN: Fun = Fun { name: "rootClaimByChainId", sig: "rootClaimByChainId(uint256)" };
pub const CREATED: Fun = Fun { name: "createdAt", sig: "createdAt()" };
pub const ENDS: Fun = Fun { name: "expectedResolution", sig: "expectedResolution()" };
pub const PROPER: Fun = Fun { name: "isGameProper", sig: "isGameProper(address)" };
pub const RESPECTED: Fun = Fun { name: "isGameRespected", sig: "isGameRespected(address)" };

pub const ESTIMATOR: &str = "0x0000000000000000000000000000000000000001";
pub const CHALLENGER_WINS: u64 = 1;
pub const SCAN_GAMES: u64 = 256;

pub const E_FLOW_PROOF_UNREAD: &str = "E_FLOW_PROOF_UNREAD";
pub const E_FLOW_PROOF_BAD: &str = "E_FLOW_PROOF_BAD";
pub const E_FLOW_GAME_TYPE: &str = "E_FLOW_GAME_TYPE";

pub fn word_u(n: u64) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[24..].copy_from_slice(&n.to_be_bytes());
    w
}

pub fn word_a(a: &[u8; 20]) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[12..].copy_from_slice(a);
    w
}

fn addr(s: &str) -> Result<[u8; 20], String> {
    let h = abi::addr_norm("address", s)?;
    let b = zikaron::hexfmt::decode(&h).ok_or_else(|| format!("not an address: {s}"))?;
    b.try_into().map_err(|_| format!("not an address: {s}"))
}

fn padded(b: &[u8]) -> Vec<u8> {
    let mut out = word_u(b.len() as u64).to_vec();
    out.extend_from_slice(b);
    out.resize(32 + b.len().div_ceil(32) * 32, 0);
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Withdrawal {
    pub nonce: [u8; 32],
    pub sender: [u8; 20],
    pub target: [u8; 20],
    pub value: [u8; 32],
    pub gas_limit: [u8; 32],
    pub data: Vec<u8>,
}

impl Withdrawal {
    fn tuple(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.nonce);
        out.extend_from_slice(&word_a(&self.sender));
        out.extend_from_slice(&word_a(&self.target));
        out.extend_from_slice(&self.value);
        out.extend_from_slice(&self.gas_limit);
        out.extend_from_slice(&word_u(6 * 32));
        out.extend_from_slice(&padded(&self.data));
        out
    }

    pub fn hash(&self) -> [u8; 32] {
        keccak(&self.tuple())
    }
}

pub fn slot(hash: &[u8; 32]) -> [u8; 32] {
    let mut b = hash.to_vec();
    b.extend_from_slice(&[0u8; 32]);
    keccak(&b)
}

pub fn initiate_call(lane: &WithdrawLane, me: &str, gas_limit: u32) -> Result<Call, String> {
    let mut data = INITIATE.selector().to_vec();
    data.extend_from_slice(&word_a(&addr(me)?));
    data.extend_from_slice(&word_u(u64::from(gas_limit)));
    data.extend_from_slice(&word_u(3 * 32));
    data.extend_from_slice(&word_u(0));
    Ok(Call { to: abi::addr_norm("passer", lane.passer)?, data })
}

pub fn token_call(lane: &WithdrawLane, token: &str, amount: &[u8; 32], gas_limit: u32) -> Result<Call, String> {
    let mut data = L2_WITHDRAW.selector().to_vec();
    data.extend_from_slice(&word_a(&addr(token)?));
    data.extend_from_slice(amount);
    data.extend_from_slice(&word_u(u64::from(gas_limit)));
    data.extend_from_slice(&word_u(4 * 32));
    data.extend_from_slice(&word_u(0));
    Ok(Call { to: abi::addr_norm("bridge", lane.l2_bridge)?, data })
}

fn word(d: &[u8], i: usize) -> Option<[u8; 32]> {
    d.get(i * 32..i * 32 + 32).and_then(|w| w.try_into().ok())
}

fn small(w: &[u8; 32]) -> Option<u64> {
    w[..24].iter().all(|b| *b == 0).then(|| u64::from_be_bytes(w[24..].try_into().unwrap_or([0; 8])))
}

pub fn passed_of(lane: &WithdrawLane, logs: &[Log]) -> Option<Withdrawal> {
    let passer = abi::addr_norm("passer", lane.passer).ok()?;
    logs.iter().filter(|l| l.address.eq_ignore_ascii_case(&passer) && l.topics.first() == Some(&MESSAGE_PASSED.topic0()) && l.topics.len() == 4).find_map(|l| {
        let a = |t: &[u8; 32]| -> [u8; 20] { t[12..].try_into().unwrap_or([0; 20]) };
        let off = usize::try_from(small(&word(&l.data, 2)?)?).ok()?;
        let len = usize::try_from(small(&word(&l.data, off / 32)?)?).ok()?;
        let data = l.data.get(off + 32..off + 32 + len)?.to_vec();
        let w = Withdrawal { nonce: l.topics[1], sender: a(&l.topics[2]), target: a(&l.topics[3]), value: word(&l.data, 0)?, gas_limit: word(&l.data, 1)?, data };
        (word(&l.data, 3)? == w.hash()).then_some(w)
    })
}

pub fn token_of(lane: &WithdrawLane, me: &str, logs: &[Log]) -> Option<(String, [u8; 32])> {
    let bridge = abi::addr_norm("bridge", lane.l2_bridge).ok()?;
    let who = word_a(&addr(me).ok()?);
    logs.iter().filter(|l| l.address.eq_ignore_ascii_case(&bridge) && l.topics.first() == Some(&WITHDRAWAL_INITIATED.topic0()) && l.topics.len() == 4 && l.topics[3] == who).find_map(|l| Some((abi::hex_of(&l.topics[2][12..]), word(&l.data, 1)?)))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputProof {
    pub state_root: [u8; 32],
    pub storage_root: [u8; 32],
    pub block_hash: [u8; 32],
}

impl OutputProof {
    pub fn root(&self) -> [u8; 32] {
        let mut b = [0u8; 32].to_vec();
        b.extend_from_slice(&self.state_root);
        b.extend_from_slice(&self.storage_root);
        b.extend_from_slice(&self.block_hash);
        keccak(&b)
    }
}

pub fn prove_call(lane: &WithdrawLane, w: &Withdrawal, game_index: u64, out: &OutputProof, proof: &[Vec<u8>]) -> Result<Call, String> {
    let mut data = PROVE.selector().to_vec();
    let tuple = w.tuple();
    let head_len = 7 * 32;
    let proof_at = head_len + tuple.len();
    data.extend_from_slice(&word_u(head_len as u64));
    data.extend_from_slice(&word_u(game_index));
    data.extend_from_slice(&[0u8; 32]);
    data.extend_from_slice(&out.state_root);
    data.extend_from_slice(&out.storage_root);
    data.extend_from_slice(&out.block_hash);
    data.extend_from_slice(&word_u(proof_at as u64));
    data.extend_from_slice(&tuple);
    data.extend_from_slice(&word_u(proof.len() as u64));
    let mut tails = Vec::new();
    let mut at = proof.len() * 32;
    for p in proof {
        data.extend_from_slice(&word_u(at as u64));
        let t = padded(p);
        at += t.len();
        tails.push(t);
    }
    for t in tails {
        data.extend_from_slice(&t);
    }
    Ok(Call { to: abi::addr_norm("portal", lane.portal)?, data })
}

pub fn finalize_call(lane: &WithdrawLane, w: &Withdrawal) -> Result<Call, String> {
    let mut data = FINALIZE.selector().to_vec();
    data.extend_from_slice(&word_u(32));
    data.extend_from_slice(&w.tuple());
    Ok(Call { to: abi::addr_norm("portal", lane.portal)?, data })
}

pub fn finalize_for_call(lane: &WithdrawLane, w: &Withdrawal, prover: &str) -> Result<Call, String> {
    let mut data = FINALIZE_EXTERNAL.selector().to_vec();
    data.extend_from_slice(&word_u(64));
    data.extend_from_slice(&word_a(&addr(prover)?));
    data.extend_from_slice(&w.tuple());
    Ok(Call { to: abi::addr_norm("portal", lane.portal)?, data })
}

pub fn tuple_of(data: &[u8]) -> Option<Withdrawal> {
    let at = usize::try_from(small(&word(data, 0)?)?).ok()?;
    let t = data.get(at..)?;
    let a = |w: [u8; 32]| -> Option<[u8; 20]> { w[..12].iter().all(|b| *b == 0).then(|| w[12..].try_into().ok()).flatten() };
    let off = usize::try_from(small(&word(t, 5)?)?).ok()?;
    let len = usize::try_from(small(&word(t, off / 32)?)?).ok()?;
    Some(Withdrawal { nonce: word(t, 0)?, sender: a(word(t, 1)?)?, target: a(word(t, 2)?)?, value: word(t, 3)?, gas_limit: word(t, 4)?, data: t.get(off + 32..off + 32 + len)?.to_vec() })
}

pub fn ask(f: Fun, args: &[[u8; 32]]) -> Vec<u8> {
    let mut d = f.selector().to_vec();
    for a in args {
        d.extend_from_slice(a);
    }
    d
}

enum Next {
    Empty,
    Hash([u8; 32]),
    Inline(rlp::Item),
}

fn next_of(child: &rlp::Item) -> Result<Next, ()> {
    match child {
        rlp::Item::Bytes(b) if b.is_empty() => Ok(Next::Empty),
        rlp::Item::Bytes(b) => <[u8; 32]>::try_from(b.as_slice()).map(Next::Hash).map_err(|_| ()),
        rlp::Item::List(_) => Ok(Next::Inline(child.clone())),
    }
}

pub fn walk(root: &[u8; 32], key: &[u8], proof: &[Vec<u8>]) -> Result<Option<Vec<u8>>, ()> {
    let nibbles: Vec<u8> = key.iter().flat_map(|b| [b >> 4, b & 0x0f]).collect();
    let mut at = 0usize;
    let mut next = Next::Hash(*root);
    let mut given = proof.iter();
    loop {
        let node = match next {
            Next::Empty => return Ok(None),
            Next::Hash(h) => {
                let raw = given.next().ok_or(())?;
                if keccak(raw) != h {
                    return Err(());
                }
                rlp::decode_all(raw).ok_or(())?
            }
            Next::Inline(item) => item,
        };
        let items = node.list().ok_or(())?;
        match items.len() {
            17 => {
                if at == nibbles.len() {
                    let v = items[16].bytes().ok_or(())?;
                    return Ok((!v.is_empty()).then(|| v.to_vec()));
                }
                next = next_of(&items[nibbles[at] as usize])?;
                at += 1;
            }
            2 => {
                let path = items[0].bytes().ok_or(())?;
                let Some(first) = path.first() else { return Err(()) };
                let flag = first >> 4;
                if flag > 3 {
                    return Err(());
                }
                let mut p: Vec<u8> = Vec::with_capacity(path.len() * 2);
                if flag & 1 == 1 {
                    p.push(first & 0x0f);
                }
                for b in &path[1..] {
                    p.push(b >> 4);
                    p.push(b & 0x0f);
                }
                let rest = &nibbles[at..];
                if flag & 2 == 2 {
                    return if rest == p.as_slice() { Ok(Some(items[1].bytes().ok_or(())?.to_vec())) } else { Ok(None) };
                }
                if !rest.starts_with(&p) {
                    return Ok(None);
                }
                at += p.len();
                next = next_of(&items[1])?;
            }
            _ => return Err(()),
        }
    }
}


pub trait Proves {
    fn l1_call(&self, at: &str, data: &[u8]) -> Result<Vec<u8>, Said>;
    fn l1_answer(&self, at: &str, data: &[u8]) -> Result<Option<Vec<u8>>, Said>;
    fn l1_now(&self) -> Result<u64, Said>;
    fn l2_head(&self) -> Result<u64, Said>;
    fn l2_header(&self, n: u64) -> Result<(Vec<(String, String)>, [u8; 32]), Said>;
    fn l2_proof(&self, node: usize, addr: &str, slot: &[u8; 32], n: u64) -> Option<(String, Result<(Vec<Vec<u8>>, Vec<Vec<u8>>), Said>)>;
    fn l1_cost(&self, gas: u64) -> Result<u128, Said>;
    fn l1_balance(&self, who: &str) -> Result<u128, Said>;
    fn l1_code(&self, who: &str) -> Result<bool, Said>;
    fn l1_limit(&self, from: &str, call: &Call) -> Result<Result<u64, String>, Said>;
}

fn read_word(p: &dyn Proves, at: &str, data: &[u8]) -> Result<[u8; 32], Said> {
    let b = p.l1_call(at, data)?;
    word(&b, 0).ok_or_else(|| (E_FLOW_PROOF_UNREAD.to_string(), format!("{at} answered no word")))
}

fn addr_word(w: &[u8; 32]) -> String {
    abi::hex_of(&w[12..])
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    pub factory: String,
    pub game_type: u32,
    pub maturity: u64,
    pub finality: u64,
    pub registry: String,
    pub paused: bool,
}

pub fn facts(p: &dyn Proves, lane: &WithdrawLane) -> Result<Facts, Said> {
    let get = |f: Fun| read_word(p, lane.portal, &ask(f, &[]));
    let n = |w: [u8; 32]| small(&w).unwrap_or(u64::MAX);
    Ok(Facts {
        factory: addr_word(&get(FACTORY)?),
        game_type: u32::try_from(n(get(GAME_TYPE)?)).unwrap_or(u32::MAX),
        maturity: n(get(MATURITY)?),
        finality: n(get(FINALITY)?),
        registry: addr_word(&get(REGISTRY)?),
        paused: get(PAUSED)?[31] == 1,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Block(u64),
    Time(u64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    pub index: u64,
    pub address: String,
    pub reach: Reach,
    pub root: [u8; 32],
    pub created: u64,
    pub ends: Option<u64>,
}

fn answered(p: &dyn Proves, at: &str, data: &[u8]) -> Result<Option<[u8; 32]>, Said> {
    Ok(p.l1_answer(at, data)?.and_then(|b| word(&b, 0)))
}

pub fn game_end(p: &dyn Proves, game: &str) -> Result<Option<u64>, Said> {
    Ok(answered(p, game, &ask(ENDS, &[]))?.and_then(|w| small(&w)))
}

pub fn game_at(p: &dyn Proves, facts: &Facts, chain: u64, i: u64) -> Result<Option<Game>, Said> {
    let b = p.l1_call(&facts.factory, &ask(GAME_AT, &[word_u(i)]))?;
    let (Some(t), Some(c), Some(g)) = (word(&b, 0), word(&b, 1), word(&b, 2)) else { return Ok(None) };
    let address = addr_word(&g);
    let Some(shape) = shape_of(p, &address, &t)? else { return Ok(None) };
    let created = small(&c).unwrap_or(u64::MAX);
    let at = |f: Fun, args: &[[u8; 32]]| answered(p, &address, &ask(f, args));
    let (reach, root, ends) = match shape {
        GameShape::Block => (at(L2_BLOCK, &[])?.map(|n| Reach::Block(small(&n).unwrap_or(0))), at(ROOT, &[])?, None),
        GameShape::SuperTime => (at(L2_SEQUENCE, &[])?.map(|t| Reach::Time(small(&t).unwrap_or(0))), at(ROOT_OF_CHAIN, &[word_u(chain)])?, None),
        GameShape::SequenceBlock => (at(L2_SEQUENCE, &[])?.map(|n| Reach::Block(small(&n).unwrap_or(0))), at(ROOT, &[])?, game_end(p, &address)?),
    };
    let (Some(reach), Some(root)) = (reach, root) else { return Ok(None) };
    Ok(Some(Game { index: i, address, reach, root, created, ends }))
}

fn shape_of(_p: &dyn Proves, _game: &str, t: &[u8; 32]) -> Result<Option<GameShape>, Said> {
    Ok(small(t).and_then(|t| u32::try_from(t).ok()).and_then(crate::table::game_shape))
}



fn ends_of(game: &Game) -> Option<u64> {
    game.ends
}

pub fn claim_wait(facts: &Facts, game: &Game) -> u64 {
    match ends_of(game) {
        Some(e) => facts.maturity.max(e.saturating_sub(game.created).saturating_add(facts.finality)),
        None => facts.maturity.saturating_add(facts.finality),
    }
}

pub fn claim_at(facts: &Facts, proven: u64, ends: Option<u64>) -> u64 {
    let after_proof = proven.saturating_add(facts.maturity);
    ends.map_or(after_proof, |e| after_proof.max(e.saturating_add(facts.finality)))
}

pub fn sound(p: &dyn Proves, facts: &Facts, game: &str) -> Result<bool, Said> {
    let a = word_a(&addr(game).map_err(|e| (E_FLOW_PROOF_UNREAD.to_string(), e))?);
    let proper = read_word(p, &facts.registry, &ask(PROPER, &[a]))?[31] == 1;
    let status = small(&read_word(p, game, &ask(STATUS, &[]))?).unwrap_or(u64::MAX);
    Ok(proper && status != CHALLENGER_WINS)
}

fn respected(p: &dyn Proves, facts: &Facts, game: &str) -> Result<bool, Said> {
    let a = word_a(&addr(game).map_err(|e| (E_FLOW_PROOF_UNREAD.to_string(), e))?);
    Ok(read_word(p, &facts.registry, &ask(RESPECTED, &[a]))?[31] == 1 && sound(p, facts, game)?)
}

fn time_of(p: &dyn Proves, n: u64) -> Result<u64, Said> {
    let (fields, _) = p.l2_header(n)?;
    fields.iter().find(|(k, _)| k == "timestamp").and_then(|(_, v)| u64::from_str_radix(v.trim_start_matches("0x"), 16).ok()).ok_or_else(|| (E_FLOW_PROOF_UNREAD.to_string(), format!("block {n} has no time")))
}

pub fn block_at(p: &dyn Proves, t: u64, from: (u64, u64)) -> Result<u64, Said> {
    let head = p.l2_head()?;
    let after = |n: u64| -> Result<bool, Said> { Ok(n > head || time_of(p, n)? > t) };
    let guess = if t >= from.1 { from.0.saturating_add((t - from.1) / 2) } else { from.0.saturating_sub((from.1 - t) / 2) }.min(head);
    let late = after(guess)?;
    if !late && after(guess + 1)? {
        return Ok(guess);
    }
    let (mut lo, mut hi) = (guess, guess + 1);
    let mut step = 1u64;
    if late {
        hi = guess;
        loop {
            if lo == 0 {
                return Err((E_FLOW_PROOF_UNREAD.to_string(), format!("no block on this chain is as early as {t}")));
            }
            lo = lo.saturating_sub(step);
            if !after(lo)? {
                break;
            }
            hi = lo;
            step = step.saturating_mul(2);
        }
    } else {
        while !after(hi)? {
            lo = hi;
            hi = hi.saturating_add(step);
            step = step.saturating_mul(2);
        }
    }
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if after(mid)? {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Ok(lo)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sent {
    pub hash: [u8; 32],
    pub block: u64,
    pub time: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picked {
    pub game: Game,
    pub l2_block: u64,
    pub out: OutputProof,
    pub proof: Vec<Vec<u8>>,
}

fn covers(g: &Game, s: Option<&Sent>) -> bool {
    match (g.reach, s) {
        (_, None) => true,
        (Reach::Block(n), Some(s)) => n >= s.block,
        (Reach::Time(t), Some(s)) => t >= s.time,
    }
}

fn block_of(p: &dyn Proves, g: &Game, s: Option<&Sent>) -> Result<u64, Said> {
    match g.reach {
        Reach::Block(n) => Ok(n),
        Reach::Time(t) => {
            let from = match s {
                Some(s) => (s.block, s.time),
                None => {
                    let h = p.l2_head()?;
                    (h, time_of(p, h)?)
                }
            };
            block_at(p, t, from)
        }
    }
}

pub fn proof_at(p: &dyn Proves, lane: &WithdrawLane, n: u64, hash: &[u8; 32], sent: bool) -> Result<(OutputProof, Vec<Vec<u8>>), Said> {
    let bad = |why: &str| (E_FLOW_PROOF_BAD.to_string(), why.to_string());
    let (fields, block_hash) = p.l2_header(n)?;
    let w = zikaron_anchor::wire::W::of(zikaron_anchor::wire::Body::Obj(fields.into_iter().map(|(k, v)| (k, zikaron_anchor::wire::W::of(zikaron_anchor::wire::Body::Str(v)))).collect()));
    let header = zikaron_anchor::ahead::header_of(&w, &block_hash).map_err(|_| bad("the block header does not hash to the block's hash"))?;
    let key = slot(hash);
    let who = addr(lane.passer).map_err(|e| bad(&e))?;
    let (mut said, mut proved) = (Vec::new(), false);
    for i in 0.. {
        let Some((node, got)) = p.l2_proof(i, lane.passer, &key, n) else { break };
        let (account, storage) = match got {
            Ok(x) => x,
            Err((_, why)) => {
                said.push(format!("{node}: {why}"));
                continue;
            }
        };
        match checked(&header.state_root, &who, &key, &account, &storage, sent) {
            Ok(storage_root) => return Ok((OutputProof { state_root: header.state_root, storage_root, block_hash }, storage)),
            Err(why) => {
                proved = true;
                said.push(format!("{node}: {why}"));
            }
        }
    }
    let all = said.join("; ");
    if proved {
        return Err(bad(&format!("no node gave a proof for block {n} that checks against the block ({all})")));
    }
    Err((E_FLOW_PROOF_UNREAD.to_string(), format!("no node gave a proof for block {n} ({all}); a node that keeps proofs this old is needed")))
}

fn checked(state_root: &[u8; 32], who: &[u8; 20], key: &[u8; 32], account: &[Vec<u8>], storage: &[Vec<u8>], sent: bool) -> Result<[u8; 32], &'static str> {
    let acct = walk(state_root, &keccak(who), account).map_err(|()| "the account proof does not walk to the state root")?.ok_or("the message passer is not in the state")?;
    let item = rlp::decode_all(&acct).ok_or("the account is not RLP")?;
    let storage_root: [u8; 32] = item.list().filter(|l| l.len() == 4).and_then(|l| l[2].bytes()).and_then(|b| b.try_into().ok()).ok_or("the account has no storage root")?;
    if sent {
        let held = walk(&storage_root, &keccak(key), storage).map_err(|()| "the storage proof does not walk to the storage root")?;
        if held.and_then(|v| rlp::decode_all(&v)).and_then(|i| i.bytes().map(<[u8]>::to_vec)) != Some(vec![1u8]) {
            return Err("the withdrawal is not marked sent in the message passer");
        }
    }
    Ok(storage_root)
}

fn claims(out: &OutputProof, g: &Game) -> bool {
    out.root() == g.root
}


pub fn pick(p: &dyn Proves, lane: &WithdrawLane, facts: &Facts, s: Option<&Sent>, prove: bool) -> Result<Option<Picked>, Said> {
    let now = p.l1_now()?;
    let count = small(&read_word(p, &facts.factory, &ask(GAME_COUNT, &[]))?).unwrap_or(0);
    let (mut shapeless, mut known, mut unlike) = (0u64, 0u64, 0u64);
    for i in (count.saturating_sub(SCAN_GAMES)..count).rev() {
        let Some(g) = game_at(p, facts, lane.from, i)? else {
            shapeless += 1;
            continue;
        };
        known += 1;
        if g.created >= now || !covers(&g, s) || !respected(p, facts, &g.address)? {
            continue;
        }
        if !prove {
            return Ok(Some(Picked { game: g, l2_block: 0, out: OutputProof { state_root: [0; 32], storage_root: [0; 32], block_hash: [0; 32] }, proof: Vec::new() }));
        }
        let n = block_of(p, &g, s)?;
        let (out, proof) = proof_at(p, lane, n, &s.map_or([0u8; 32], |s| s.hash), s.is_some())?;
        if !claims(&out, &g) {
            unlike += 1;
            continue;
        }
        return Ok(Some(Picked { game: g, l2_block: n, out, proof }));
    }
    if known == 0 && shapeless > 0 {
        return Err((E_FLOW_GAME_TYPE.to_string(), format!("the portal's games (type {}) are of no kind this version reads, or do not answer as their kind does", facts.game_type)));
    }
    if unlike > 0 {
        return Err((E_FLOW_PROOF_BAD.to_string(), format!("{unlike} games cover this withdrawal and none claims the output root this node proves")));
    }
    Ok(None)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    Unproven,
    Proven { game: String, at: u64 },
    Reprove { game: String },
    Finalizable { game: String, at: u64 },
    Finalized,
}

pub fn stage(p: &dyn Proves, lane: &WithdrawLane, facts: &Facts, hash: &[u8; 32], me: &str) -> Result<Stage, Said> {
    let who = word_a(&addr(me).map_err(|e| (E_FLOW_PROOF_UNREAD.to_string(), e))?);
    if read_word(p, lane.portal, &ask(FINALIZED, &[*hash]))?[31] == 1 {
        return Ok(Stage::Finalized);
    }
    let b = p.l1_call(lane.portal, &ask(PROVEN, &[*hash, who]))?;
    let (Some(g), Some(t)) = (word(&b, 0), word(&b, 1)) else { return Err((E_FLOW_PROOF_UNREAD.to_string(), "the portal's proven record reads short".into())) };
    let at = small(&t).unwrap_or(0);
    if at == 0 {
        return Ok(Stage::Unproven);
    }
    let game = addr_word(&g);
    if !sound(p, facts, &game)? {
        return Ok(Stage::Reprove { game });
    }
    match p.l1_call(lane.portal, &ask(CHECK, &[*hash, who])) {
        Ok(_) => Ok(Stage::Finalizable { game, at }),
        Err(_) => Ok(Stage::Proven { game, at }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_withdrawal_hash_and_its_slot_follow_the_portal_encoding() {
        let w = Withdrawal { nonce: word_u(1), sender: [0x11; 20], target: [0x11; 20], value: word_u(5), gas_limit: word_u(100_000), data: Vec::new() };
        let mut flat = Vec::new();
        for x in [word_u(1), word_a(&[0x11; 20]), word_a(&[0x11; 20]), word_u(5), word_u(100_000), word_u(192), word_u(0)] {
            flat.extend_from_slice(&x);
        }
        assert_eq!(w.hash(), keccak(&flat), "victim: one whose proof names a withdrawal the portal never sees");
        assert_ne!(slot(&w.hash()), w.hash());
        let again = Withdrawal { data: vec![1, 2, 3], ..w.clone() };
        assert_ne!(again.hash(), w.hash());
    }

    #[test]
    fn a_proof_that_does_not_hash_to_its_root_is_refused() {
        let leaf = rlp::list(&[rlp::bytes(&[0x20]), rlp::bytes(&rlp::bytes(&[1]))]);
        let root = keccak(&leaf);
        assert!(walk(&root, &[], std::slice::from_ref(&leaf)).is_ok());
        let mut forged = leaf.clone();
        let n = forged.len() - 1;
        forged[n] ^= 1;
        assert!(walk(&root, &[], &[forged]).is_err(), "victim: one handed a forged proof by a node, who would pay a mainnet fee for nothing");
    }

    #[test]
    fn the_prove_call_carries_the_tuple_the_index_and_each_proof_node() {
        let lane = crate::table::OP_WITHDRAW;
        let w = Withdrawal { nonce: word_u(1), sender: [0x11; 20], target: [0x11; 20], value: word_u(5), gas_limit: word_u(100_000), data: Vec::new() };
        let out = OutputProof { state_root: [1; 32], storage_root: [2; 32], block_hash: [3; 32] };
        let c = prove_call(&lane, &w, 7, &out, &[vec![0xaa; 40], vec![0xbb; 3]]).unwrap();
        assert_eq!(&c.data[..4], &PROVE.selector());
        assert_eq!(word(&c.data[4..], 1), Some(word_u(7)));
        assert_eq!(word(&c.data[4..], 3), Some([1; 32]));
        let at = usize::try_from(small(&word(&c.data[4..], 6).unwrap()).unwrap()).unwrap();
        assert_eq!(word(&c.data[4..], at / 32), Some(word_u(2)), "two proof nodes");
        assert_eq!(out.root(), keccak(&[[0u8; 32], [1; 32], [2; 32], [3; 32]].concat()));
    }
}
