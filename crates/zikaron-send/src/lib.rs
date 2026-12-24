#![forbid(unsafe_code)]

pub mod agree;
pub mod batch;
pub mod behind;
pub mod book;
pub mod checked;
pub mod face;
pub mod fingerprint;
pub mod gate;
pub mod issue;
pub mod keep;
pub mod kitsindex;
pub mod node;
pub mod notices;
pub mod one;
pub mod proofs;
pub mod recipient;
pub mod sent;
pub mod shut;
pub mod sites;
pub mod withdraw;

pub use zikaron_anchor::trouble::{node_said, said, Code, Trouble, Why};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Note {
    Stage(u8),
    Balance,
}

pub trait End {
    type Fail: From<Trouble> + From<zikaron_seal::Trouble>;
    fn code_of(f: &Self::Fail) -> Option<String>;
    fn put_out(f: Self::Fail, tx: &str) -> Self::Fail;
    fn read_queue(&self) -> Result<zikaron_seal::queue::Queue, Self::Fail>;
    fn write_queue(&self, q: &zikaron_seal::queue::Queue) -> Result<(), Self::Fail>;
    fn pile(&self) -> Result<Vec<Vec<u8>>, Self::Fail>;
    fn behind(&self, lacks: &[String]) -> Self::Fail;
    fn unread(&self, f: Self::Fail) -> Self::Fail;
    fn unread_on(&self, chains: &[u64], f: Self::Fail) -> Self::Fail {
        let _ = chains;
        self.unread(f)
    }
    fn mark(&self) -> Result<Option<zikaron_seal::unfetched::State>, Self::Fail>;
    fn lift(&self) -> Result<(), Self::Fail>;
    fn machine(&self) -> Result<std::path::PathBuf, Self::Fail>;
    fn tail(&self) -> Result<(), Self::Fail> {
        Ok(())
    }
    fn note(&self, _n: Note) {}
}

pub trait Facts {
    fn known(&self) -> zikaron_anchor::scan::Known;
    fn known_single(&self) -> zikaron_anchor::scan::Known {
        self.known()
    }
    fn add(&self, runs: &[(Vec<u64>, zikaron_anchor::scan::Sightings)], thin: &[u64]);
}

type Added = (Vec<(Vec<u64>, zikaron_anchor::scan::Sightings)>, Vec<u64>);

pub struct Collected {
    known: zikaron_anchor::scan::Known,
    single: zikaron_anchor::scan::Known,
    added: std::sync::Mutex<Vec<Added>>,
}

impl Collected {
    pub fn of(f: &dyn Facts) -> Collected {
        Collected { known: f.known(), single: f.known_single(), added: std::sync::Mutex::new(Vec::new()) }
    }

    pub fn replay(&self, f: &dyn Facts) {
        let added = std::mem::take(&mut *self.added.lock().unwrap_or_else(|e| e.into_inner()));
        for (runs, thin) in added {
            f.add(&runs, &thin);
        }
    }
}

impl Facts for Collected {
    fn known(&self) -> zikaron_anchor::scan::Known {
        self.known.clone()
    }
    fn known_single(&self) -> zikaron_anchor::scan::Known {
        self.single.clone()
    }
    fn add(&self, runs: &[(Vec<u64>, zikaron_anchor::scan::Sightings)], thin: &[u64]) {
        self.added.lock().unwrap_or_else(|e| e.into_inner()).push((runs.to_vec(), thin.to_vec()));
    }
}

pub struct Bare;

impl Facts for Bare {
    fn known(&self) -> zikaron_anchor::scan::Known {
        zikaron_anchor::scan::Known::default()
    }
    fn add(&self, _runs: &[(Vec<u64>, zikaron_anchor::scan::Sightings)], _thin: &[u64]) {}
}
