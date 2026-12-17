use crate::table::{self as eb, BridgeKind, EthLane, Flow};

use crate::abi::{self, hex_of, Kind, Landed};
use crate::host::{Book, Chains, Reads, Receipt, Said};

pub const E_FLOW_UNREAD: &str = "E_FLOW_UNREAD";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Signing,
    Sent,
    Late,
    Arriving,
    Unfinished,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Judged {
    NoLane,
    Gone,
    At(State, Option<Said>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arrive {
    Gone,
    DepositFailed,
    At(State, Option<Said>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Way {
    pub kind: Kind,
    pub portal: &'static str,
    pub arrive: Option<&'static str>,
}

pub fn way_of(lane: &EthLane) -> Way {
    way(lane.bridge.kind, lane.bridge.log, lane.bridge.arrive, lane.to)
}

pub fn way(kind: BridgeKind, portal: &'static str, arrive: Option<&'static str>, to: u64) -> Way {
    let kind = match kind {
        BridgeKind::Op => Kind::Op,
        BridgeKind::Arb => Kind::Arb { chain: to },
    };
    Way { kind, portal, arrive }
}

pub fn arrival_of(g: &Receipt, portal: &str, kind: Kind) -> Option<String> {
    let topic = match kind {
        Kind::Op => abi::TRANSACTION_DEPOSITED.topic0(),
        Kind::Arb { .. } => abi::INBOX_MESSAGE_DELIVERED.topic0(),
    };
    let l = g.logs.iter().find(|l| l.address.eq_ignore_ascii_case(portal) && l.topics.first() == Some(&topic))?;
    let landed = Landed { block_hash: l.block_hash, log_index: l.index, topics: l.topics.clone(), data: l.data.clone() };
    abi::arrival_hash(kind, &landed).ok().map(|h| hex_of(&h))
}


pub fn finished(g: &Receipt, arrive: Option<&str>, native: bool) -> bool {
    let t = abi::finalized_topic(native);
    g.status == 1 && arrive.is_none_or(|arrive| g.logs.iter().any(|l| l.address.eq_ignore_ascii_case(arrive) && l.topics.first() == Some(&t)))
}

pub fn arrive<C: Chains, B: Book>(chains: &C, book: &B, f: &mut Flow<B::X>, w: Way, native: bool, late: bool) -> Arrive {
    let sent_tx = eb::step(f, eb::STEP_DEPOSIT).map(|s| s.tx.clone()).unwrap_or_default();
    if sent_tx.is_empty() {
        return Arrive::At(State::Signing, None);
    }
    if eb::step(f, eb::STEP_DEPOSIT).is_some_and(|s| s.state == eb::FAILED) {
        return Arrive::DepositFailed;
    }
    if eb::step(f, eb::STEP_ARRIVE).is_none_or(|s| s.tx.is_empty()) {
        let on = match chains.on(f.from) {
            Ok(on) => on,
            Err(why) => return Arrive::At(State::Sent, Some((E_FLOW_UNREAD.to_string(), why))),
        };
        let got = match on.receipt(&sent_tx) {
            Ok(None) => return Arrive::At(if late { State::Late } else { State::Sent }, None),
            Ok(Some(g)) => g,
            Err(e) => return Arrive::At(State::Sent, Some(e)),
        };
        if got.status == 0 {
            return Arrive::DepositFailed;
        }
        let Some(hash) = arrival_of(&got, w.portal, w.kind) else {
            return Arrive::At(State::Sent, Some((E_FLOW_UNREAD.to_string(), format!("{sent_tx} 的收据里没有存入那一条"))));
        };
        let id = f.id.clone();
        let mut set = |x: &mut Flow<B::X>| {
            eb::step_mut(x, eb::STEP_DEPOSIT).state = eb::LANDED.into();
            let to = x.to;
            let a = eb::step_mut(x, eb::STEP_ARRIVE);
            a.chain = to;
            a.tx = hash.clone();
        };
        set(f);
        let _ = book.change(&id, &mut set);
    }
    let arrive = eb::step(f, eb::STEP_ARRIVE).map(|s| s.tx.clone()).unwrap_or_default();
    let on = match chains.on(f.to) {
        Ok(on) => on,
        Err(why) => return Arrive::At(State::Arriving, Some((E_FLOW_UNREAD.to_string(), why))),
    };
    match on.receipt(&arrive) {
        Ok(Some(g)) if finished(&g, w.arrive, native) => {
            let _ = book.done(&f.id);
            Arrive::Gone
        }
        Ok(Some(g)) if g.status == 1 => Arrive::At(State::Unfinished, None),
        Ok(Some(_)) => {
            if eb::step(f, eb::STEP_ARRIVE).is_none_or(|s| s.state != eb::FAILED) {
                let id = f.id.clone();
                eb::step_mut(f, eb::STEP_ARRIVE).state = eb::FAILED.into();
                let _ = book.change(&id, &mut |x| eb::step_mut(x, eb::STEP_ARRIVE).state = eb::FAILED.into());
            }
            Arrive::At(State::Failed, None)
        }
        Ok(None) => Arrive::At(if late { State::Late } else { State::Arriving }, None),
        Err(e) => Arrive::At(State::Arriving, Some(e)),
    }
}

pub fn judge<C: Chains, B: Book>(chains: &C, book: &B, now: u64, f: &mut Flow<B::X>) -> Judged {
    let Some(lane) = eb::lane(f.from, f.to) else { return Judged::NoLane };
    let late = now.saturating_sub(f.began) > lane.expect_secs;
    match arrive(chains, book, f, way_of(&lane), true, late) {
        Arrive::Gone => Judged::Gone,
        Arrive::DepositFailed => {
            let _ = book.done(&f.id);
            Judged::Gone
        }
        Arrive::At(s, u) => Judged::At(s, u),
    }
}

pub fn still_in_flight<R: Reads, C: Chains>(from: &R, chains: &C, w: Way, native: bool, f: &Flow<impl Sized>) -> Result<Option<String>, Said> {
    let tx = eb::step(f, eb::STEP_DEPOSIT).map(|s| s.tx.clone()).unwrap_or_default();
    let Some(got) = from.receipt(&tx)? else { return Ok(None) };
    if got.status == 0 {
        return Ok(None);
    }
    let Some(hash) = arrival_of(&got, w.portal, w.kind) else { return Ok(None) };
    let to = chains.on(f.to).map_err(|why| (E_FLOW_UNREAD.to_string(), why))?;
    match to.receipt(&hash)? {
        Some(g) if finished(&g, w.arrive, native) => Ok(None),
        _ => Ok(Some(hash)),
    }
}
