pub use zikaron_vault::unfetched::*;

use crate::envelope::{self as env, Doc, Expect, Ident, Owner, SETTINGS_DIR};
use crate::keybox::LocalKey;
use crate::names::NameKey;
use crate::trouble::{OfDisk, Trouble};
use std::path::Path;

pub fn read(home: &Path, local: &LocalKey, names: &NameKey, number: &str) -> Result<Option<State>, Trouble> {
    let rel = rel();
    let at = home.join(&rel);
    let raw = match std::fs::read(&at) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(Trouble::io(&e, &at.display().to_string())),
    };
    let ex = Expect { owner: Some(Owner::Home(number.to_string())), doc: Doc::Unfetched, rel: Some(rel.clone()) };
    let plain = env::open_with(local, &ex, &raw, &rel, Some(names))?;
    of_plain(&plain, &at.display().to_string()).map(Some)
}

pub fn write(home: &Path, local: &LocalKey, number: &str, s: &State) -> Result<(), Trouble> {
    let sealed = env::seal_checked(local, &Ident { owner: Owner::Home(number.to_string()), doc: Doc::Unfetched, logical: rel() }, &render(s))?;
    crate::land::put_at(&home.join(SETTINGS_DIR), FILE, &sealed)
}

pub fn clear(home: &Path) -> Result<(), Trouble> {
    let at = home.join(rel());
    match std::fs::remove_file(&at) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(Trouble::io(&e, &at.display().to_string())),
    }
}
