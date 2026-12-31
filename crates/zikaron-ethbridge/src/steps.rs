use crate::table::{self as eb, Flow, WithdrawLane};

use crate::abi::Call;
use crate::host::{Book, Chains, Decimal, Reads, Receipt, Said};
use crate::withdraw::{self as wd, Proves, Stage, Withdrawal};

pub const E_FLOW_L1_SHORT: &str = "E_FLOW_L1_SHORT";
pub const E_FLOW_USDT0: &str = "E_FLOW_USDT0";
pub const E_FLOW_CLAIM_FAILS: &str = "E_FLOW_CLAIM_FAILS";
pub const E_FLOW_L1_CODE: &str = "E_FLOW_L1_CODE";
pub const E_FLOW_NOT_YET: &str = "E_FLOW_NOT_YET";

pub const BIRTH_MARGIN_SECS: u64 = 600;

pub fn since_birth(chain: u64, began: u64, now: u64) -> Option<u64> {
    if began == 0 || began > now.saturating_add(BIRTH_MARGIN_SECS) {
        return None;
    }
    let secs = now.saturating_sub(began).saturating_add(BIRTH_MARGIN_SECS).max(crate::table::FLOW_SCAN_SECS);
    Some(zikaron_anchor::deploy::blocks_in(chain, secs.saturating_mul(1_000)))
}

pub fn lane_for(from: u64, to: u64) -> Option<WithdrawLane> {
    eb::withdraw_lane(from, to)
}

pub struct Checked {
    pub need: u128,
    pub have: u128,
    pub claim_after: u64,
}

fn afford(need: u128, have: u128) -> bool {
    have >= need
}



fn provable_now(p: &dyn Proves, lane: &WithdrawLane) -> Result<(wd::Facts, Option<wd::Game>), Said> {
    let facts = wd::facts(p, lane)?;
    let g = wd::pick(p, lane, &facts, None, true)?.ok_or_else(|| (wd::E_FLOW_GAME_TYPE.to_string(), "the portal has no game this version can prove against; nothing was sent".to_string()))?;
    Ok((facts, Some(g.game)))
}

pub fn check(p: &dyn Proves, lane: &WithdrawLane, me: &str, token: bool) -> Result<Checked, Said> {
    let need = p.l1_cost(eb::PROVE_GAS + eb::FINALIZE_GAS)?;
    let have = p.l1_balance(me)?;
    if !afford(need, have) {
        return Err((E_FLOW_L1_SHORT.to_string(), format!("mainnet holds {have} wei; proving and claiming need about {need} wei; nothing was sent")));
    }
    if !token && p.l1_code(me)? {
        return Err((E_FLOW_L1_CODE.to_string(), format!("{me} has code on mainnet; the claimed ETH could stay in the portal; nothing was sent")));
    }
    let (facts, game) = provable_now(p, lane)?;
    let claim_after = game.as_ref().map_or(facts.maturity.saturating_add(facts.finality), |g| wd::claim_wait(&facts, g));
    Ok(Checked { need, have, claim_after })
}

fn hex(b: &[u8]) -> String {
    crate::abi::hex_of(b)
}

fn bytes(h: &str) -> Option<Vec<u8>> {
    zikaron::hexfmt::decode(h.trim())
}

pub fn withdrawal_of<X>(f: &Flow<X>) -> Option<Withdrawal> {
    let w32 = |k: &str| f.kept(k).and_then(bytes).and_then(|b| <[u8; 32]>::try_from(b).ok());
    let a20 = |k: &str| f.kept(k).and_then(bytes).and_then(|b| <[u8; 20]>::try_from(b).ok());
    Some(Withdrawal { nonce: w32(eb::KEEP_NONCE)?, sender: a20(eb::KEEP_SENDER)?, target: a20(eb::KEEP_TARGET)?, value: w32(eb::KEEP_VALUE)?, gas_limit: w32(eb::KEEP_GAS)?, data: bytes(f.kept(eb::KEEP_DATA).unwrap_or("0x")).unwrap_or_default() })
}

pub fn keep_withdrawal<X>(x: &mut Flow<X>, w: &Withdrawal, block: u64) {
    x.put(eb::KEEP_HASH, &hex(&w.hash()));
    x.put(eb::KEEP_NONCE, &hex(&w.nonce));
    x.put(eb::KEEP_SENDER, &hex(&w.sender));
    x.put(eb::KEEP_TARGET, &hex(&w.target));
    x.put(eb::KEEP_VALUE, &hex(&w.value));
    x.put(eb::KEEP_GAS, &hex(&w.gas_limit));
    x.put(eb::KEEP_DATA, &hex(&w.data));
    x.put(eb::KEEP_L2_BLOCK, &block.to_string());
}

pub fn found<X>(dec: &dyn Decimal, me: &str, from: u64, to: u64, tx: &str, got: &Receipt, now: u64) -> Option<Flow<X>> {
    let lane = lane_for(from, to)?;
    let w = wd::passed_of(&lane, &got.logs)?;
    let me20 = bytes(me)?;
    let (kind, coin, amount) = match wd::token_of(&lane, me, &got.logs) {
        Some((coin, amount)) if lane.takes(&coin) => (eb::KIND_TOKEN_WITHDRAW, coin.to_ascii_lowercase(), dec.decimal(&amount)),
        Some(_) => return None,
        None if w.sender.as_slice() == me20.as_slice() && w.target.as_slice() == me20.as_slice() => (eb::KIND_ETH_WITHDRAW, eb::COIN_NATIVE.to_string(), dec.decimal(&w.value)),
        None => return None,
    };
    let mut f = eb::withdraw(&crate::find::id_of(me, now, tx), kind, from, to, me, &coin, &amount, now);
    keep_withdrawal(&mut f, &w, got.block);
    eb::step_sent(&mut f, eb::STEP_INITIATE, tx);
    eb::step_mut(&mut f, eb::STEP_INITIATE).state = eb::LANDED.into();
    Some(f)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Signing,
    Sent,
    Failed,
    AwaitGame,
    Provable,
    Reprove,
    Proven,
    ClaimSent,
    Finalizable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Judged {
    NoLane,
    Gone,
    At(State, Option<Said>),
}

fn put_all<B: Book>(book: &B, f: &mut Flow<B::X>, puts: &[(&str, String)], next_at: Option<u64>) {
    for (k, v) in puts {
        f.put(k, v);
    }
    if next_at.is_some() {
        f.next_at = next_at;
    }
    let p: Vec<(String, String)> = puts.iter().map(|(k, v)| ((*k).to_string(), v.clone())).collect();
    let id = f.id.clone();
    let _ = book.change(&id, &mut |x| {
        for (k, v) in &p {
            x.put(k, v);
        }
        if next_at.is_some() {
            x.next_at = next_at;
        }
    });
}

fn read_sent<C: Chains, B: Book>(chains: &C, book: &B, lane: &WithdrawLane, f: &mut Flow<B::X>) -> Option<Said> {
    let pending: Vec<(String, String, u64)> = f.steps.iter().filter(|s| s.state == eb::SENT && !s.tx.is_empty()).map(|s| (s.step.clone(), s.tx.clone(), if s.chain == 0 { f.from } else { s.chain })).collect();
    let mut unread = None;
    for (name, tx, chain) in pending {
        let on = match chains.on(chain) {
            Ok(on) => on,
            Err(why) => {
                unread = Some((crate::judge::E_FLOW_UNREAD.to_string(), why));
                continue;
            }
        };
        match on.receipt(&tx) {
            Ok(Some(g)) => {
                let ok = g.status == 1;
                eb::step_landed(f, &name, ok);
                if name == eb::STEP_INITIATE && ok {
                    if let Some(w) = wd::passed_of(lane, &g.logs) {
                        keep_withdrawal(f, &w, g.block);
                    }
                }
                let (st, keep) = (eb::step(f, &name).cloned().unwrap_or_default(), f.keep.clone());
                let id = f.id.clone();
                let _ = book.change(&id, &mut |y| {
                    if let Some(x) = y.steps.iter_mut().find(|x| x.step == name) {
                        *x = st.clone();
                    }
                    y.keep = keep.clone();
                });
            }
            Ok(None) => {}
            Err(e) => unread = Some(e),
        }
    }
    unread
}

fn sent_of<B: Book>(p: &dyn Proves, book: &B, f: &mut Flow<B::X>, w: &Withdrawal) -> Option<wd::Sent> {
    let block: u64 = f.kept(eb::KEEP_L2_BLOCK)?.parse().ok()?;
    let time = match f.kept(eb::KEEP_L2_TIME).and_then(|x| x.parse().ok()) {
        Some(t) => t,
        None => {
            let (fields, _) = p.l2_header(block).ok()?;
            let t = fields.iter().find(|(k, _)| k == "timestamp").and_then(|(_, v)| u64::from_str_radix(v.trim_start_matches("0x"), 16).ok())?;
            put_all(book, f, &[(eb::KEEP_L2_TIME, t.to_string())], None);
            t
        }
    };
    Some(wd::Sent { hash: w.hash(), block, time })
}

pub fn judge<C: Chains, B: Book>(p: &dyn Proves, chains: &C, book: &B, now: u64, f: &mut Flow<B::X>) -> Judged {
    let Some(lane) = lane_for(f.from, f.to) else { return Judged::NoLane };
    let unread = read_sent(chains, book, &lane, f);
    let init = eb::step(f, eb::STEP_INITIATE).cloned().unwrap_or_default();
    if init.tx.is_empty() {
        return Judged::At(State::Signing, unread);
    }
    match init.state.as_str() {
        eb::FAILED => return Judged::At(State::Failed, unread),
        eb::LANDED => {}
        _ => return Judged::At(State::Sent, unread),
    }
    let Some(w) = withdrawal_of(f) else { return Judged::At(State::Sent, Some(unread.unwrap_or_else(|| (crate::judge::E_FLOW_UNREAD.to_string(), "the withdrawal's message is not read yet".into())))) };
    let facts = match wd::facts(p, &lane) {
        Ok(x) => x,
        Err(e) => return Judged::At(State::AwaitGame, Some(e)),
    };
    let sending = |f: &Flow<B::X>, n: &str| eb::step(f, n).is_some_and(|s| s.state == eb::SENT);
    match wd::stage(p, &lane, &facts, &w.hash(), &f.key) {
        Err(e) => Judged::At(State::AwaitGame, Some(e)),
        Ok(Stage::Finalized) => {
            let _ = book.done(&f.id);
            Judged::Gone
        }
        Ok(Stage::Unproven) if sending(f, eb::STEP_PROVE) => Judged::At(State::Sent, unread),
        Ok(Stage::Unproven) => {
            let Some(sent) = sent_of(p, book, f, &w) else { return Judged::At(State::Sent, Some((wd::E_FLOW_PROOF_UNREAD.to_string(), "the withdrawal's block time is not read yet".into()))) };
            match wd::pick(p, &lane, &facts, Some(&sent), false) {
                Ok(Some(_)) => {
                    if f.kept(eb::KEEP_PROVABLE_AT).is_none() {
                        put_all(book, f, &[(eb::KEEP_PROVABLE_AT, now.to_string())], None);
                    }
                    Judged::At(State::Provable, unread)
                }
                Ok(None) => Judged::At(State::AwaitGame, unread),
                Err(e) => Judged::At(State::AwaitGame, Some(e)),
            }
        }
        Ok(Stage::Reprove { .. }) => Judged::At(State::Reprove, unread),
        Ok(Stage::Proven { game, at }) | Ok(Stage::Finalizable { game, at }) => {
            let claim_at = wd::game_end(p, &game).ok().map(|ends| wd::claim_at(&facts, at, ends));
            put_all(book, f, &[(eb::KEEP_PROVEN_AT, at.to_string()), (eb::KEEP_GAME, game)], claim_at);
            if sending(f, eb::STEP_FINALIZE) {
                return Judged::At(State::ClaimSent, unread);
            }
            let finalizable = matches!(wd::stage(p, &lane, &facts, &w.hash(), &f.key), Ok(Stage::Finalizable { .. }));
            Judged::At(if finalizable { State::Finalizable } else { State::Proven }, unread)
        }
    }
}

pub struct Next {
    pub step: &'static str,
    pub call: Call,
    pub floor: u64,
}


fn claim_floor(p: &dyn Proves, lane: &WithdrawLane, w: &Withdrawal, signer: &str) -> Result<u64, Said> {
    let probe = wd::finalize_for_call(lane, w, signer).map_err(|e| (wd::E_FLOW_PROOF_UNREAD.to_string(), e))?;
    p.l1_limit(wd::ESTIMATOR, &probe)?.map_err(|why| (E_FLOW_CLAIM_FAILS.to_string(), format!("the claim's inner call would fail on mainnet ({why}); nothing was sent")))
}

pub fn next<B: Book>(p: &dyn Proves, book: &B, f: &mut Flow<B::X>, state: State, signer: &str) -> Result<Next, Said> {
    let lane = lane_for(f.from, f.to).ok_or_else(|| (crate::judge::E_FLOW_UNREAD.to_string(), "this withdrawal's lane is not in this version's table".to_string()))?;
    let w = withdrawal_of(f).ok_or_else(|| (crate::judge::E_FLOW_UNREAD.to_string(), "the withdrawal's message is not read yet".to_string()))?;
    let form = |e: String| (wd::E_FLOW_PROOF_UNREAD.to_string(), e);
    match state {
        State::Provable | State::Reprove => {
            let facts = wd::facts(p, &lane)?;
            let sent = sent_of(p, book, f, &w).ok_or_else(|| (wd::E_FLOW_PROOF_UNREAD.to_string(), "the withdrawal's block time is not read yet".to_string()))?;
            let g = wd::pick(p, &lane, &facts, Some(&sent), true)?.ok_or_else(|| (E_FLOW_NOT_YET.to_string(), "no game covers this withdrawal yet".to_string()))?;
            Ok(Next { step: eb::STEP_PROVE, call: wd::prove_call(&lane, &w, g.game.index, &g.out, &g.proof).map_err(form)?, floor: 0 })
        }
        State::Finalizable => Ok(Next { step: eb::STEP_FINALIZE, call: wd::finalize_call(&lane, &w).map_err(form)?, floor: claim_floor(p, &lane, &w, signer)? }),
        _ => Err((E_FLOW_NOT_YET.to_string(), "nothing waits for a hand".to_string())),
    }
}

pub fn opened<B: Book>(book: &B, id: &str, step: &str) {
    let _ = book.change(id, &mut |x| {
        let st = eb::step_mut(x, step);
        st.state = String::new();
        st.tx = String::new();
    });
}

pub trait Unsigned {
    fn signing_here(&self, id: &str) -> bool;
    fn pending(&self, chain: u64, from: &str) -> bool;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Settled<X> {
    Wait,
    Fill(Flow<X>),
    Drop,
}

pub fn unsent<X>(f: &Flow<X>) -> bool {
    !f.steps.iter().any(|s| !s.tx.is_empty() || s.state == eb::LANDED)
}

pub fn settle<C: Chains, X>(chains: &C, dec: &dyn Decimal, host: &dyn Unsigned, f: &Flow<X>, known: &[Flow<X>], head: Option<u64>, now: u64) -> Settled<X> {
    if !unsent(f) || host.signing_here(&f.id) {
        return Settled::Wait;
    }
    let from = f.steps.first().map_or(f.from, |s| if s.chain == 0 { f.from } else { s.chain });
    if host.pending(from, &f.key) {
        return Settled::Wait;
    }
    let ours = f.kind == eb::KIND || f.kind == eb::KIND_ETH_WITHDRAW || f.kind == eb::KIND_TOKEN_WITHDRAW;
    if !ours {
        return Settled::Drop;
    }
    let Some(head) = head else { return Settled::Wait };
    let Some(back) = since_birth(from, f.began, now) else { return Settled::Wait };
    let Ok(on) = chains.on(from) else { return Settled::Wait };
    let start = head.saturating_sub(back);
    match found_unsent(&on, chains, dec, f, known, start, head) {
        Ok(Some(x)) => Settled::Fill(x),
        Ok(None) => Settled::Drop,
        Err(_) => Settled::Wait,
    }
}

fn found_unsent<R: Reads, C: Chains, X>(on: &R, chains: &C, dec: &dyn Decimal, f: &Flow<X>, known: &[Flow<X>], start: u64, head: u64) -> Result<Option<Flow<X>>, Said> {
    if f.kind == eb::KIND {
        let Some(lane) = eb::lane(f.from, f.to) else { return Ok(None) };
        for lg in on.logs(lane.bridge.send, crate::find::eth_topics(&f.key), 1, start, head)? {
            if lg.tx.is_empty() || crate::find::known_tx(known, eb::STEP_DEPOSIT, &lg.tx) {
                continue;
            }
            let amount = crate::find::word_of(&lg.data, 0).map(|w| dec.decimal(&w)).unwrap_or_default();
            if !f.amount.is_empty() && amount != f.amount {
                continue;
            }
            let mut probe: Flow<X> = eb::deposit(&f.id, lane.from, lane.to, &f.key, &amount, f.began);
            eb::sent(&mut probe, &lg.tx);
            if let Some(arrive) = crate::judge::still_in_flight(on, chains, crate::judge::way_of(&lane), true, &probe)? {
                return Ok(Some(crate::find::recognized(&f.id, &lane, &f.key, &amount, &lg.tx, arrive, f.began)));
            }
        }
        return Ok(None);
    }
    let Some(lane) = lane_for(f.from, f.to) else { return Ok(None) };
    let me = crate::find::key_topic(&f.key);
    let who = if f.kind == eb::KIND_ETH_WITHDRAW { vec![vec![hex(&wd::MESSAGE_PASSED.topic0())], vec![], vec![me.clone()], vec![me]] } else { vec![vec![hex(&wd::WITHDRAWAL_INITIATED.topic0())], vec![], vec![], vec![me]] };
    let at = if f.kind == eb::KIND_ETH_WITHDRAW { lane.passer } else { lane.l2_bridge };
    let subject = if f.kind == eb::KIND_ETH_WITHDRAW { 2 } else { 3 };
    for lg in on.logs(at, who, subject, start, head)? {
        if lg.tx.is_empty() || crate::find::known_tx(known, eb::STEP_INITIATE, &lg.tx) {
            continue;
        }
        let Some(got) = on.receipt(&lg.tx)? else { continue };
        if got.status != 1 {
            continue;
        }
        let Some(mut x) = found::<X>(dec, &f.key, f.from, f.to, &lg.tx, &got, f.began) else { continue };
        if x.kind != f.kind || (!f.amount.is_empty() && x.amount != f.amount) {
            continue;
        }
        x.id = f.id.clone();
        return Ok(Some(x));
    }
    Ok(None)
}
