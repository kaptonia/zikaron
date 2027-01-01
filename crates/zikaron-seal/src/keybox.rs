pub use zikaron_vault::keybox::*;

use crate::trouble::{Code, OfDisk, Trouble};
use std::path::{Path, PathBuf};
use zikaron_vault::disk::Disk;

#[derive(Debug)]
struct Folder;

pub fn vault(dir: PathBuf, file: String, lock: String) -> Vault {
    Vault::new(dir, file, lock, std::sync::Arc::new(Folder))
}

impl Disk for Folder {
    fn hold(&self, at: &Path) -> Result<Held, Trouble> {
        if let Some(d) = at.parent() {
            std::fs::create_dir_all(d).map_err(|e| Trouble::io(&e, &d.display().to_string()))?;
        }
        let mut o = zikaron_os::Options::new();
        o.create(true).read(true).write(true).truncate(false);
        zikaron_os::owner_only(&mut o);
        let file = o.open(at).map_err(|e| Trouble::io(&e, &at.display().to_string()))?;
        if !zikaron_os::lock_wait(&file) {
            return Err(Trouble::new(Code::KeyboxLocked, at.display().to_string()));
        }
        Ok(Held::by(file))
    }

    fn read(&self, at: &Path) -> Result<Option<Vec<u8>>, Trouble> {
        match std::fs::read(at) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Trouble::io(&e, &at.display().to_string())),
        }
    }

    fn put(&self, dir: &Path, name: &str, bytes: &[u8]) -> Result<(), Trouble> {
        std::fs::create_dir_all(dir).map_err(|e| Trouble::io(&e, &dir.display().to_string()))?;
        crate::land::put_at(dir, name, bytes)
    }

    fn over(&self, from: &Path, to: &Path) -> Result<(), Trouble> {
        zikaron_os::rename_over(from, to).map_err(|u| Trouble::io(&u.error, &u.at.display().to_string()))
    }

    fn remove(&self, at: &Path) -> Result<bool, Trouble> {
        match std::fs::remove_file(at) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(Trouble::io(&e, &at.display().to_string())),
        }
    }

    fn random(&self, buf: &mut [u8]) -> Result<(), Trouble> {
        crate::trouble::fill_random(buf)
    }
}
