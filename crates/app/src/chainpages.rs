pub const NAME: usize = 0;
pub const CHAIN: usize = 1;
pub const FROM: usize = 2;
pub const NODES: usize = 3;
pub const REST: usize = 4;
pub const CONTRACTS: usize = 5;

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
