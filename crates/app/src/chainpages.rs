pub const NAME: usize = 0;
pub const CHAIN: usize = 1;
pub const FROM: usize = 2;
pub const NODES: usize = 3;
pub const REST: usize = 4;
pub const INDEXES: usize = 5;
pub const CONTRACTS: usize = 6;

pub fn blank(contracts: &[String]) -> Vec<String> {
    let mut cells = vec![String::new(); CONTRACTS];
    cells.extend(contracts.iter().cloned());
    cells
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judged<V> {
    pub cells: Vec<String>,
    pub each: Vec<V>,
}

impl<V> Judged<V> {
    pub fn stands(&self, cells: &[String]) -> bool {
        self.cells == cells
    }
}

pub fn each<K: Copy, V>(all: &[K], mut one: impl FnMut(K) -> V) -> Vec<(K, V)> {
    all.iter().map(|k| (*k, one(*k))).collect()
}

pub fn said(failed: &[(String, String)]) -> Option<String> {
    if failed.is_empty() {
        return None;
    }
    Some(failed.iter().map(|(label, why)| format!("{label}: {why}")).collect::<Vec<_>>().join(" \u{b7} "))
}

pub fn may_next(failed_here: bool, checking: bool) -> bool {
    !checking && !failed_here
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    Save,
    Hold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Online {
    pub chains: usize,
    pub read: usize,
    pub up: usize,
}

impl Online {
    pub fn of(chains: &[u64], read: impl Fn(u64) -> Option<bool>) -> Online {
        Online { chains: chains.len(), read: chains.iter().filter(|c| read(**c).is_some()).count(), up: chains.iter().filter(|c| read(**c) == Some(true)).count() }
    }

    pub fn all(&self) -> bool {
        self.chains > 0 && self.up == self.chains
    }
}

pub fn order<C>(mut chains: Vec<C>, rank: impl Fn(&C) -> u8) -> Vec<C> {
    chains.sort_by_key(|c| rank(c));
    chains
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gas {
    Held(u128),
    Failed(crate::lang::Words),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GasReads {
    pub who: Option<crate::key::Address>,
    pub each: Vec<(u64, Gas)>,
    pub turn: u64,
    pub voided: Vec<(u64, u64)>,
}

impl GasReads {
    pub fn of(&self, chain: u64, who: &crate::key::Address) -> Option<&Gas> {
        if self.who.as_ref() != Some(who) {
            return None;
        }
        self.each.iter().find(|(c, _)| *c == chain).map(|(_, g)| g)
    }

    pub fn landed(&mut self, who: crate::key::Address, chain: u64, gas: Gas) {
        if self.who != Some(who) {
            self.each.clear();
            self.who = Some(who);
        }
        self.each.retain(|(c, _)| *c != chain);
        self.each.push((chain, gas));
        self.each.sort_by_key(|(c, _)| *c);
    }

    pub fn forget(&mut self, chains: &[u64]) {
        self.each.retain(|(c, _)| !chains.contains(c));
    }

    pub fn begin(&mut self) -> u64 {
        self.turn += 1;
        self.turn
    }

    pub fn void(&mut self, chain: u64) {
        self.each.retain(|(c, _)| *c != chain);
        self.voided.retain(|(c, _)| *c != chain);
        self.voided.push((chain, self.turn));
    }

    pub fn landed_in(&mut self, who: crate::key::Address, chain: u64, gas: Gas, turn: u64) {
        if self.voided.iter().any(|(c, at)| *c == chain && *at >= turn) {
            return;
        }
        self.landed(who, chain, gas);
    }

    pub fn owed_since(&self, turn: u64, but: Option<u64>) -> bool {
        self.voided.iter().any(|(c, at)| *at >= turn && Some(*c) != but)
    }

    pub fn clear(&mut self) {
        let turn = self.turn;
        *self = GasReads { turn, ..GasReads::default() };
    }
}

pub fn read_gas(chains: Vec<(u64, Vec<String>)>, who: crate::key::Address, turn: u64) -> crate::task::Done {
    use crate::task::{Done, Kind};
    crate::task::stage_at(Kind::ChainGas, 0);
    let total = chains.len() as u64;
    let mut done = 0u64;
    let each: Vec<zikaron_anchor::endpoints::Each<Vec<crate::chainx::Endpoint>>> = chains
        .into_iter()
        .map(|(c, nodes)| zikaron_anchor::endpoints::Each::new(c, nodes.iter().filter_map(|u| crate::chainx::typed(&format!("{c}={u}")).ok()).collect(), Some(zikaron_anchor::patience::within(6))))
        .collect();
    let got = zikaron_anchor::endpoints::each_chain(each, move |chain, eps: Vec<crate::chainx::Endpoint>| crate::chainx::balance(&eps, chain, &who).map(|(wei, _)| wei).map_err(|f| crate::lang::both_of(|| f.human().to_string())), |chain, got| {
        done += 1;
        crate::task::count(Kind::ChainGas, done, total);
        crate::task::land_part(Done::ChainGas { who, chain, gas: gas_of(got), turn });
    });
    Done::ChainsGas { who, each: got.iter().map(|(c, g)| (*c, gas_of(g))).collect(), turn }
}

fn gas_of(got: &zikaron_anchor::endpoints::Got<u128, crate::lang::Words>) -> Gas {
    match got {
        zikaron_anchor::endpoints::Got::Read(w) => Gas::Held(*w),
        zikaron_anchor::endpoints::Got::Failed(why) => Gas::Failed(why.clone()),
        zikaron_anchor::endpoints::Got::Late | zikaron_anchor::endpoints::Got::Lost => Gas::Failed(crate::lang::both_of(|| crate::lang::t(crate::lang::Key::TokScanUnanswered))),
    }
}
