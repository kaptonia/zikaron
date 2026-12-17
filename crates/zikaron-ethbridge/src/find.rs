use crate::table::{self as eb, EthLane, Flow};

use crate::abi::{self, hex_of, Kind};
use crate::host::{Book, Chains, Decimal, Reads, Receipt, Said};
use crate::judge::{arrival_of, still_in_flight, way_of};

pub fn id_of(me: &str, now: u64, amount: &str) -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
    let h = zikaron::cryptox::keccak256(format!("{me}|{now}|{nanos}|{amount}").as_bytes());
    h[..8].iter().map(|b| format!("{b:02x}")).collect()
}

pub fn key_topic(me: &str) -> String {
    format!("0x000000000000000000000000{}", me.trim().trim_start_matches("0x").to_ascii_lowercase())
}

pub fn word_of(d: &[u8], i: usize) -> Option<[u8; 32]> {
    d.get(32 * i..32 * (i + 1)).and_then(|w| <[u8; 32]>::try_from(w).ok())
}

pub fn known_tx<X>(known: &[Flow<X>], name: &str, tx: &str) -> bool {
    known.iter().any(|f| eb::step(f, name).is_some_and(|s| s.tx.eq_ignore_ascii_case(tx)))
}

#[allow(clippy::too_many_arguments)]
pub fn recognized<X>(id: &str, lane: &EthLane, me: &str, amount: &str, tx: &str, arrive: String, now: u64) -> Flow<X> {
    let mut f = eb::deposit(id, lane.from, lane.to, me, amount, now);
    eb::sent(&mut f, tx);
    eb::step_mut(&mut f, eb::STEP_DEPOSIT).state = eb::LANDED.into();
    eb::step_mut(&mut f, eb::STEP_ARRIVE).tx = arrive;
    f
}

pub fn eth_topics(me: &str) -> Vec<Vec<String>> {
    vec![vec![hex_of(&abi::ETH_DEPOSIT_INITIATED.topic0())], vec![key_topic(me)]]
}

pub fn eth_initiated(lane: &EthLane, me: &str, got: &Receipt) -> bool {
    let want = eth_topics(me);
    match way_of(lane).kind {
        Kind::Arb { .. } => true,
        Kind::Op => got.logs.iter().any(|l| l.address.eq_ignore_ascii_case(lane.bridge.send) && want.iter().zip(&l.topics).filter(|(w, t)| w.first().is_some_and(|w| w.eq_ignore_ascii_case(&hex_of(&t[..])))).count() == want.len()),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn scan_lane<R: Reads, C: Chains, B: Book, D: Decimal>(from: &R, chains: &C, book: &B, dec: &D, lane: &EthLane, me: &str, start: u64, head: u64, known: &[Flow<B::X>], now: u64) -> Result<(usize, usize), Said> {
    let (mut found, mut added) = (0, 0);
    for lg in from.logs(lane.bridge.send, eth_topics(me), 1, start, head)? {
        let tx = lg.tx;
        if tx.is_empty() || known_tx(known, eb::STEP_DEPOSIT, &tx) {
            continue;
        }
        found += 1;
        let amount = word_of(&lg.data, 0).map(|w| dec.decimal(&w)).unwrap_or_default();
        let mut f: Flow<B::X> = eb::deposit(&id_of(me, now, &tx), lane.from, lane.to, me, &amount, now);
        eb::sent(&mut f, &tx);
        if let Some(arrive) = still_in_flight(from, chains, way_of(lane), true, &f)? {
            let f = recognized(&f.id, lane, me, &amount, &tx, arrive, now);
            book.found(eb::STEP_DEPOSIT, &tx, f)?;
            added += 1;
        }
    }
    Ok((found, added))
}

pub fn find_one<R: Reads, D: Decimal, X>(on: &R, dec: &D, lane: &EthLane, got: &Receipt, me: &str, tx: &str, now: u64) -> Result<Option<Flow<X>>, Said> {
    let w = way_of(lane);
    if !eth_initiated(lane, me, got) {
        return Ok(None);
    }
    let Some(arrive) = arrival_of(got, w.portal, w.kind) else { return Ok(None) };
    let value = on.value(tx)?.map(|w| dec.decimal(&w)).unwrap_or_default();
    Ok(Some(recognized(&id_of(me, now, tx), lane, me, &value, tx, arrive, now)))
}
