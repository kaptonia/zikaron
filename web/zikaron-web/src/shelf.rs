use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use zikaron_vault::disk::{Disk, Held};
use zikaron_vault::{Code, Trouble};

pub type Random = fn(&mut [u8]) -> bool;

pub type Change = (String, Option<Vec<u8>>);

#[derive(Default)]
struct Inner {
    kept: BTreeMap<String, Vec<u8>>,
    drafts: BTreeMap<String, Option<Vec<u8>>>,
    leaving: BTreeMap<String, Option<Vec<u8>>>,
    first: First,
}

#[derive(Default)]
enum First {
    #[default]
    Goes,
    Stops,
    Stopped(String, Vec<u8>),
    Landed(String, Vec<u8>),
}

pub struct Shelf {
    inner: Mutex<Inner>,
    random: Random,
}

impl std::fmt::Debug for Shelf {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Shelf")
    }
}

fn key_of(at: &Path) -> String {
    at.to_string_lossy().replace('\\', "/")
}

impl Shelf {
    pub fn new(kept: impl IntoIterator<Item = (String, Vec<u8>)>, random: Random) -> Arc<Shelf> {
        Arc::new(Shelf { inner: Mutex::new(Inner { kept: kept.into_iter().collect(), ..Inner::default() }), random })
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn get(&self, key: &str) -> Option<Vec<u8>> {
        let i = self.inner();
        match i.drafts.get(key).or_else(|| i.leaving.get(key)) {
            Some(d) => d.clone(),
            None => i.kept.get(key).cloned(),
        }
    }

    pub fn set(&self, key: &str, bytes: Vec<u8>) {
        self.inner().drafts.insert(key.to_string(), Some(bytes));
    }

    pub fn drop_key(&self, key: &str) {
        self.inner().drafts.insert(key.to_string(), None);
    }

    pub fn keys(&self) -> Vec<String> {
        let i = self.inner();
        let mut out: BTreeMap<&String, bool> = i.kept.keys().map(|k| (k, true)).collect();
        out.extend(i.leaving.iter().chain(&i.drafts).map(|(k, b)| (k, b.is_some())));
        out.into_iter().filter(|(_, there)| *there).map(|(k, _)| k.clone()).collect()
    }

    pub fn leave(&self) -> Vec<Change> {
        let mut i = self.inner();
        i.leaving = std::mem::take(&mut i.drafts);
        i.leaving.iter().map(|(k, b)| (k.clone(), b.clone())).collect()
    }

    pub fn landed(&self, took: bool) {
        let mut i = self.inner();
        let left = std::mem::take(&mut i.leaving);
        if took {
            for (k, b) in left {
                match b {
                    Some(b) => i.kept.insert(k, b),
                    None => i.kept.remove(&k),
                };
            }
        }
    }

    pub fn undo(&self) {
        self.inner().drafts.clear();
    }

    pub fn stop_at_the_first_write(&self) {
        self.inner().first = First::Stops;
    }

    pub fn first_write(&self) -> Option<Change> {
        let mut i = self.inner();
        match std::mem::take(&mut i.first) {
            First::Stopped(k, b) => Some((k, Some(b))),
            _ => None,
        }
    }

    pub fn first_write_landed(&self, key: String, bytes: Vec<u8>) {
        self.inner().first = First::Landed(key, bytes);
    }

    pub fn fill(&self, buf: &mut [u8]) -> Result<(), Trouble> {
        if (self.random)(buf) { Ok(()) } else { Err(Trouble::new(Code::Unknown, "random")) }
    }
}

impl Disk for Shelf {
    fn hold(&self, _at: &Path) -> Result<Held, Trouble> {
        Ok(Held::by(()))
    }

    fn read(&self, at: &Path) -> Result<Option<Vec<u8>>, Trouble> {
        Ok(self.get(&key_of(at)))
    }

    fn put(&self, dir: &Path, name: &str, bytes: &[u8]) -> Result<(), Trouble> {
        let key = key_of(&dir.join(name));
        let mut i = self.inner();
        match std::mem::take(&mut i.first) {
            First::Goes => {
                i.drafts.insert(key, Some(bytes.to_vec()));
                Ok(())
            }
            First::Stops | First::Stopped(..) => {
                i.first = First::Stopped(key.clone(), bytes.to_vec());
                Err(Trouble::new(Code::Unknown, format!("{key} is stored first")))
            }
            First::Landed(k, b) => {
                i.kept.insert(k.clone(), b.clone());
                if k != key || b != bytes {
                    i.drafts.insert(key, Some(bytes.to_vec()));
                }
                Ok(())
            }
        }
    }

    fn over(&self, from: &Path, to: &Path) -> Result<(), Trouble> {
        let from = key_of(from);
        let b = self.get(&from).ok_or_else(|| Trouble::new(Code::FileMissing, from.clone()))?;
        self.set(&key_of(to), b);
        self.drop_key(&from);
        Ok(())
    }

    fn remove(&self, at: &Path) -> Result<bool, Trouble> {
        let key = key_of(at);
        let had = self.get(&key).is_some();
        if had {
            self.drop_key(&key);
        }
        Ok(had)
    }

    fn random(&self, buf: &mut [u8]) -> Result<(), Trouble> {
        self.fill(buf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seven(b: &mut [u8]) -> bool {
        b.fill(7);
        true
    }

    #[test]
    fn a_change_the_browser_did_not_store_is_taken_back() {
        let s = Shelf::new([("a".to_string(), b"1".to_vec())], seven);
        s.set("a", b"2".to_vec());
        s.set("b", b"3".to_vec());
        assert_eq!(s.leave().len(), 2);
        s.set("c", b"4".to_vec());
        s.landed(false);
        assert_eq!(s.get("c"), Some(b"4".to_vec()), "what was changed while it was being stored is not of it");
        s.undo();
        assert_eq!((s.get("a"), s.get("b")), (Some(b"1".to_vec()), None), "victim: one told a record is kept that is gone after a reload");
        s.drop_key("a");
        s.set("b", b"3".to_vec());
        assert_eq!(s.keys(), ["b"]);
        s.leave();
        assert_eq!((s.get("a"), s.keys()), (None, vec!["b".to_string()]));
        s.landed(true);
        assert_eq!((s.get("a"), s.get("b"), s.leave().len()), (None, Some(b"3".to_vec()), 0));
    }

    #[test]
    fn the_first_write_can_be_held_back_until_it_is_stored() {
        let s = Shelf::new([("a".to_string(), b"0".to_vec())], seven);
        let at = Path::new("");
        s.stop_at_the_first_write();
        assert!(s.put(at, "a", b"1").is_err());
        assert_eq!(s.get("a"), Some(b"0".to_vec()));
        assert_eq!(s.first_write(), Some(("a".to_string(), Some(b"1".to_vec()))));
        s.first_write_landed("a".into(), b"1".to_vec());
        assert!(s.put(at, "a", b"1").is_ok() && s.leave().is_empty(), "written once already");
        assert_eq!(s.get("a"), Some(b"1".to_vec()));
        assert!(s.put(at, "a", b"2").is_ok());
        assert_eq!(s.leave(), vec![("a".to_string(), Some(b"2".to_vec()))]);
    }
}
