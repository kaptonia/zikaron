use crate::trouble::Trouble;
use std::path::Path;

pub struct Held {
    _kept: Box<dyn std::any::Any>,
}

impl Held {
    pub fn by(kept: impl std::any::Any) -> Held {
        Held { _kept: Box::new(kept) }
    }
}

pub trait Disk: std::fmt::Debug + Send + Sync {
    fn hold(&self, at: &Path) -> Result<Held, Trouble>;
    fn read(&self, at: &Path) -> Result<Option<Vec<u8>>, Trouble>;
    fn put(&self, dir: &Path, name: &str, bytes: &[u8]) -> Result<(), Trouble>;
    fn over(&self, from: &Path, to: &Path) -> Result<(), Trouble>;
    fn remove(&self, at: &Path) -> Result<bool, Trouble>;
    fn random(&self, buf: &mut [u8]) -> Result<(), Trouble>;
}
