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

#[derive(Clone, Debug, Default)]
pub(crate) struct Place {
    pub(crate) latest: Option<u64>,
    pub(crate) pending: Option<u64>,
    pub(crate) held: Vec<Option<bool>>,
}

impl Place {
    pub(crate) fn count(&self) -> Option<u64> {
        self.pending.map(|p| self.latest.map_or(p, |l| p.max(l)))
    }

    pub(crate) fn whole(&self) -> bool {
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

pub(crate) fn first_free(places: &[&Place], asked: usize, own: &[Own]) -> Option<u64> {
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

pub(crate) fn holds(w: &crate::wire::W, from: &[u8; 20], nonce: u64) -> bool {
    let sender = w.member("from").and_then(|x| x.as_str()).and_then(zikaron::hexfmt::decode);
    !w.is_null() && sender.is_none_or(|s| s == from) && w.member("nonce").and_then(crate::tx::hex_qty).is_none_or(|n| n == nonce)
}

pub(crate) const COUNT: &str = "eth_getTransactionCount";

pub(crate) fn of_this(own: &[Own], chain: u64, from: &[u8; 20]) -> Vec<Own> {
    own.iter().filter(|o| o.may_be(chain, from)).cloned().collect()
}
