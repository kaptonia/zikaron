pub use zikaron_vault::envelope::*;

use crate::keybox::LocalKey;
use crate::trouble::{Code, OfDisk, Trouble};
use std::path::Path;

pub fn new_label(whose: Option<(String, String)>) -> Result<Label, Trouble> {
    let mut n = [0u8; 16];
    crate::trouble::fill_random(&mut n)?;
    Ok(Label::numbered(n, whose))
}

fn nonce() -> Result<[u8; NONCE], Trouble> {
    let mut n = [0u8; NONCE];
    crate::trouble::fill_random(&mut n)?;
    Ok(n)
}

pub fn seal_with(key: &LocalKey, id: &Ident, plain: &[u8]) -> Result<Vec<u8>, Trouble> {
    envelope(key.bytes(), id, &nonce()?, plain)
}

pub fn seal_checked(key: &LocalKey, id: &Ident, plain: &[u8]) -> Result<Vec<u8>, Trouble> {
    let doc = id.doc;
    if let Some(shape) = doc.canonical_shape() {
        if let Err(t) = zikaron::json::parse(plain) {
            return Err(Trouble::new(shape, format!("{} {t:?}", doc.tag())));
        }
    }
    seal_with(key, id, plain)
}

pub fn read_label(root: &Path, key: &LocalKey) -> Result<Option<Label>, Trouble> {
    let at = label_path(root);
    let bytes = match std::fs::read(&at) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(Trouble::io(&e, &at.display().to_string())),
    };
    let ex = Expect { owner: Some(Owner::Label), doc: Doc::HomeLabel, rel: Some(label_rel()) };
    let plain = open_with(key, &ex, &bytes, &at.display().to_string(), None)?;
    let l = Label::parse(&plain).ok_or_else(|| Trouble::new(Code::SettingsShape, format!("{} {}", Doc::HomeLabel.tag(), at.display())))?;
    Ok(Some(l))
}
