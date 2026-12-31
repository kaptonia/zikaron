use crate::node::{self, Endpoint};
use crate::rpc;
use crate::trouble::{Code, Trouble, Why};
use zikaron::json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Own {
    pub chain: Option<u64>,
    pub from: Option<[u8; 20]>,
    pub nonce: u64,
    pub tx: [u8; 32],
}

impl Own {
    pub fn of_raw(raw: &[u8]) -> Option<Own> {
        let (tx, from) = crate::send::Unsigned::of_raw(raw)?;
        Some(Own { chain: Some(tx.chain_id), from: Some(from), nonce: tx.nonce, tx: zikaron::cryptox::keccak256(raw) })
    }

    fn may_be(&self, chain: u64, from: &[u8; 20]) -> bool {
        self.chain.is_none_or(|c| c == chain) && self.from.is_none_or(|f| f == *from)
    }

    fn proven(&self) -> bool {
        self.chain.is_some() && self.from.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gap {
    pub next: u64,
    pub nonce: u64,
}

impl Gap {
    pub fn trouble(self) -> Trouble {
        Trouble::new(Code::NonceGap, Why::NonceGap { next: self.next, nonce: self.nonce })
    }
}

#[derive(Clone, Debug, Default)]
struct Place {
    latest: Option<u64>,
    pending: Option<u64>,
    held: Vec<Option<bool>>,
}

impl Place {
    fn count(&self) -> Option<u64> {
        self.pending.map(|p| self.latest.map_or(p, |l| p.max(l)))
    }

    fn whole(&self) -> bool {
        self.latest.is_some() && self.pending.is_some()
    }

    fn holds(&self, i: usize) -> Option<bool> {
        self.held.get(i).copied().flatten()
    }

    fn counts_past_a_gap(&self, own: &[Own], at: u64) -> bool {
        let lacks = own.iter().enumerate().any(|(i, o)| o.nonce == at && self.holds(i) == Some(false));
        lacks && own.iter().enumerate().any(|(i, o)| o.nonce > at && self.holds(i) == Some(true))
    }
}

fn taken(places: &[&Place], own: &[Own], at: u64) -> bool {
    let mine = |i: usize| places.iter().any(|p| p.holds(i) == Some(true));
    own.iter().enumerate().filter(|(_, o)| o.nonce == at).any(|(i, o)| mine(i) || (o.proven() && places.iter().any(|p| p.count().is_some_and(|c| c > at) && !p.counts_past_a_gap(own, at))))
}

fn first_free(places: &[&Place], asked: usize, own: &[Own]) -> Option<u64> {
    let mut counts: Vec<u64> = places.iter().filter_map(|p| p.count()).collect();
    counts.sort_unstable_by(|a, b| b.cmp(a));
    let most = *counts.first()?;
    let vouched = match counts.get(1) {
        Some(second) if asked > 1 => *second,
        _ => return Some(match asked {
            1 => walked(places, own, most),
            _ => most,
        }),
    };
    let mined = places.iter().filter_map(|p| p.latest).max().unwrap_or(0);
    Some(walked(places, own, vouched.max(mined)))
}

fn walked(places: &[&Place], own: &[Own], from: u64) -> u64 {
    let mut at = from;
    while taken(places, own, at) {
        match at.checked_add(1) {
            Some(next) => at = next,
            None => break,
        }
    }
    at
}

enum Said {
    Latest(Option<u64>, Vec<Option<bool>>),
    Pending(Option<u64>),
}

fn holds(w: &crate::wire::W, from: &[u8; 20], nonce: u64) -> bool {
    let sender = w.member("from").and_then(|x| x.as_str()).and_then(zikaron::hexfmt::decode);
    !w.is_null() && sender.is_none_or(|s| s == from) && w.member("nonce").and_then(crate::tx::hex_qty).is_none_or(|n| n == nonce)
}

fn read(eps: &[Endpoint], chain: u64, from: &[u8; 20], own: &[Own], enough: impl Fn(&[Place]) -> bool) -> Vec<Place> {
    let mine: Vec<&Endpoint> = eps.iter().filter(|e| e.chain == chain).collect();
    let keys = crate::endpoints::places_of(mine.iter().map(|e| e.url.for_transport()));
    let mut seen: Vec<String> = Vec::new();
    let mut lanes: Vec<(usize, bool, Box<dyn rpc::Endpoint + Send>)> = Vec::new();
    for (e, key) in mine.iter().zip(keys) {
        if seen.contains(&key) {
            continue;
        }
        let url = e.url.for_transport();
        if crate::oneread::passed_over(url).is_none() {
            for pending in [true, false] {
                lanes.extend(node::endpoint_at(url).map(|h| (seen.len(), pending, node::one_ask(h))));
            }
        }
        seen.push(key);
    }
    let at: Vec<usize> = lanes.iter().map(|(i, _, _)| *i).collect();
    let n = seen.len();
    let gathered = move |slots: &[Option<Said>]| -> Vec<Place> {
        let mut out = vec![Place::default(); n];
        for (i, s) in at.iter().zip(slots) {
            match s {
                Some(Said::Latest(l, held)) => (out[*i].latest, out[*i].held) = (*l, held.clone()),
                Some(Said::Pending(p)) => out[*i].pending = *p,
                None => {}
            }
        }
        out
    };
    let (who, own) = (*from, own.to_vec());
    let got = crate::endpoints::until_enough(
        lanes,
        move |(_, pending, mut ep)| {
            if pending {
                return Said::Pending(crate::patience::ask(ep.as_mut(), COUNT, &crate::send::nonce_params(&who)).ok().and_then(|w| crate::tx::hex_qty(&w)));
            }
            let latest = Value::Arr(vec![Value::Str(zikaron::hexfmt::encode(&who)), Value::Str("latest".into())]);
            let Some(l) = crate::patience::ask(ep.as_mut(), COUNT, &latest).ok().and_then(|w| crate::tx::hex_qty(&w)) else { return Said::Latest(None, Vec::new()) };
            let held = own
                .iter()
                .map(|o| match o.nonce >= l {
                    true => ep.call("eth_getTransactionByHash", &Value::Arr(vec![Value::Str(zikaron::hexfmt::encode(&o.tx))])).ok().map(|w| holds(&w, &who, o.nonce)),
                    false => Some(false),
                })
                .collect();
            Said::Latest(Some(l), held)
        },
        || Said::Pending(None),
        |slots| enough(&gathered(slots)),
        |s| matches!(s, Said::Latest(Some(_), _) | Said::Pending(Some(_))),
    );
    gathered(&got)
}

const COUNT: &str = "eth_getTransactionCount";

fn of_this(own: &[Own], chain: u64, from: &[u8; 20]) -> Vec<Own> {
    own.iter().filter(|o| o.may_be(chain, from)).cloned().collect()
}

pub fn pick(eps: &[Endpoint], chain: u64, from: &[u8; 20], own: &[Own]) -> Option<u64> {
    let own = of_this(own, chain, from);
    let settled = |places: &[Place]| {
        let whole: Vec<&Place> = places.iter().filter(|p| p.whole()).collect();
        if whole.len() == places.len() {
            return true;
        }
        if whole.len() < 2 {
            return false;
        }
        first_free(&whole, places.len(), &own).is_some_and(|at| !whole.iter().any(|p| p.count().is_some_and(|c| c > at)) && !own.iter().any(|o| o.nonce == at))
    };
    let places = read(eps, chain, from, &own, settled);
    first_free(&places.iter().collect::<Vec<_>>(), places.len(), &own)
}

pub fn next(eps: &[Endpoint], chain: u64, from: &[u8; 20], own: &[Own]) -> Result<u64, Trouble> {
    if let Some(n) = pick(eps, chain, from, own) {
        return Ok(n);
    }
    let r = node::ask(eps, COUNT, &crate::send::nonce_params(from))?;
    let node = eps.first().map(|e| e.url.said()).unwrap_or_default();
    r.value.as_str().and_then(node::wei).and_then(|n| u64::try_from(n).ok()).ok_or_else(|| Trouble::new(Code::Unreachable, Why::NonceUnread { node }))
}

pub fn gap(eps: &[Endpoint], chain: u64, from: &[u8; 20], own: &[Own], nonce: u64) -> Option<Gap> {
    let own: Vec<Own> = of_this(own, chain, from).into_iter().filter(|o| o.nonce < nonce).collect();
    let reached = |places: &[Place]| places.iter().any(|p| p.latest.is_some_and(|l| l >= nonce));
    let places = read(eps, chain, from, &own, reached);
    if reached(&places) || !places.iter().all(|p| p.whole() && p.held.iter().all(Option::is_some)) {
        return None;
    }
    first_free(&places.iter().collect::<Vec<_>>(), places.len(), &own).filter(|at| *at < nonce).map(|next| Gap { next, nonce })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn own(nonce: u64) -> Own {
        Own { chain: Some(1), from: Some([1; 20]), nonce, tx: [nonce as u8; 32] }
    }

    fn at(latest: u64, pending: u64, held: &[bool]) -> Place {
        Place { latest: Some(latest), pending: Some(pending), held: held.iter().map(|h| Some(*h)).collect() }
    }

    fn free(places: &[Place], own: &[Own]) -> Option<u64> {
        first_free(&places.iter().collect::<Vec<_>>(), places.len(), own)
    }

    #[test]
    fn a_slot_is_taken_only_with_proof() {
        assert_eq!(free(&[at(5, 6, &[]), at(5, 5, &[])], &[]), Some(5), "one node alone counts a slot nobody here sent in; victim: a seller whose every later transaction waits behind it for ever");
        assert_eq!(free(&[at(5, 6, &[]), at(5, 6, &[])], &[]), Some(6), "two places count it");
        assert_eq!(free(&[at(5, 9, &[]), at(5, 7, &[]), at(5, 5, &[])], &[]), Some(7), "as far as the second of them");
        assert_eq!(free(&[at(5, 6, &[true]), at(5, 5, &[false])], &[own(5)]), Some(6), "sent from here and held by one node; victim: one whose good transaction is replaced by the next");
        assert_eq!(free(&[at(5, 5, &[false]), at(5, 5, &[false])], &[own(5)]), Some(5), "sent from here and held by none");
        assert_eq!(free(&[at(6, 6, &[]), at(5, 5, &[])], &[]), Some(6), "a node that saw the block is ahead, not wrong");
        assert_eq!(free(&[at(5, 8, &[])], &[]), Some(8), "one place: its own count");
    }

    #[test]
    fn a_node_that_counts_past_a_gap_is_no_proof_of_the_slots_before() {
        let sent = [own(5), own(6)];
        assert_eq!(free(&[at(5, 7, &[false, true]), at(5, 5, &[false, false])], &sent), Some(5), "it shows the second and not the first, so its count says nothing of the first");
        assert_eq!(free(&[at(5, 6, &[false]), at(5, 5, &[false])], &sent[..1]), Some(6), "it counts the slot and shows no hash at all: a node that keeps its pool to itself");
        assert_eq!(free(&[at(5, 7, &[true, true]), at(5, 5, &[false, false])], &sent), Some(7));
    }

    #[test]
    fn a_record_of_another_key_or_chain_is_not_this_ones() {
        let from = [1; 20];
        let all = [own(5), Own { chain: Some(2), ..own(5) }, Own { from: Some([2; 20]), ..own(5) }, Own { chain: None, ..own(5) }];
        assert_eq!(of_this(&all, 1, &from).len(), 2);
        assert_eq!(free(&[at(5, 6, &[false]), at(5, 5, &[false])], &all[3..]), Some(5), "a record that does not say its chain proves nothing by itself");
    }

    #[test]
    fn a_signed_transaction_says_its_chain_its_sender_and_its_slot() {
        let key = [7u8; 32];
        let fees = crate::send::Fees::fallback();
        let (raw, hash) = crate::send::sign_plain(&key, 42, [3; 20], 9, b"xy", fees, 11).expect("signed");
        assert_eq!(Own::of_raw(&raw), Some(Own { chain: Some(42), from: zikaron::cryptox::address_of_privkey(&key), nonce: 11, tx: hash }));
        assert_eq!(Own::of_raw(b"\x02\xc0"), None);
    }
}
