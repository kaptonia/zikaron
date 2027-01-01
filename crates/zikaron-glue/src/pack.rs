pub use zikaron_ledger::pack::*;

use crate::landing;
use crate::names::MANIFEST;
use std::path::Path;
use zikaron_kit::v2::kit as kit2;

impl From<landing::Trouble> for Trouble {
    fn from(t: landing::Trouble) -> Trouble {
        match t {
            landing::Trouble::Occupied(p) => Trouble::Occupied(p),
            landing::Trouble::Io(p, w) => Trouble::Io(p, w),
        }
    }
}

pub fn export(out: &Path, mut b: Bundle) -> Result<Landed, Trouble> {
    crate::seam_v2();
    if out.exists() {
        return Err(Trouble::Occupied(out.to_string_lossy().into_owned()));
    }
    let dropped = prepare(&mut b)?;

    let staging = landing::staging_beside(out)?;
    let _ = std::fs::remove_dir_all(&staging);
    let landed = lay_and_verify(&staging, &b);
    match landed {
        Ok(((entries, files, kit_id), bare)) => {
            if let Err(t) = landing::land_tree(out, &staging) {
                let _ = std::fs::remove_dir_all(&staging);
                return Err(Trouble::from(t));
            }
            Ok(Landed {
                entries,
                files,
                kit_id,
                dropped,
                bare,
            })
        }
        Err(t) => {
            let _ = std::fs::remove_dir_all(&staging);
            Err(t)
        }
    }
}

pub fn export_as(out: &Path, b: Bundle, form: Form) -> Result<Landed, Trouble> {
    crate::seam_v2();
    if form == Form::Folder {
        return export(out, b);
    }
    if out.exists() {
        return Err(Trouble::Occupied(out.to_string_lossy().into_owned()));
    }
    let laid = landing::staging_beside(out)?;
    let landed = export(&laid, b);
    let packed = match landed {
        Ok(l) => crate::container::pack_dir(&laid, out).map(|_| l).map_err(|t| match t {
            crate::container::PackTrouble::Land(t) => Trouble::from(t),
            crate::container::PackTrouble::File(b) => Trouble::Io(out.to_string_lossy().into_owned(), format!("{}: {}", b.code(), b.subject())),
        }),
        Err(t) => Err(t),
    };
    let _ = std::fs::remove_dir_all(&laid);
    packed
}

fn lay_and_verify(staging: &Path, b: &Bundle) -> Result<((usize, usize, String), Vec<Bare>), Trouble> {
    mkdir(staging)?;
    let mut bare = Vec::new();
    for (rel, bytes) in enumeration(b) {
        if rel == MANIFEST {
            bare = bare_in(&b.entries, &bytes);
        }
        put_under(staging, &rel, bytes.as_slice())?;
    }
    match kit2::walk(staging) {
        Ok(en) => verdict_of(kit2::verify_kit(&en)).map(|v| (v, bare)),
        Err(subject) => Err(Trouble::Refused(zikaron_kit::v2::tokens::KitToken::Unreadable.as_str().to_string(), Some(subject))),
    }
}

fn put_under(root: &Path, rel: &str, bytes: &[u8]) -> Result<(), Trouble> {
    let full = root.join(rel);
    if let Some(p) = full.parent() {
        mkdir(p)?;
    }
    write(&full, bytes)
}

fn mkdir(p: &Path) -> Result<(), Trouble> {
    landing::mkdir(p).map_err(Trouble::from)
}

fn write(p: &Path, bytes: &[u8]) -> Result<(), Trouble> {
    landing::put(p, bytes).map_err(Trouble::from)
}

pub fn gather(root: &Path, prefix: &str, out: &mut Vec<(String, Vec<u8>)>) -> Result<(), Trouble> {
    crate::seam_v2();
    let read_dir = |e: std::io::Error| Trouble::Io(root.to_string_lossy().into_owned(), format!("read directory {}: {e}", root.display()));
    let listing = std::fs::read_dir(root).map_err(read_dir)?;
    let mut names: Vec<std::ffi::OsString> = Vec::new();
    for item in listing {
        let e = item.map_err(read_dir)?;
        names.push(e.file_name());
    }
    names.sort_by(|a, b| a.as_encoded_bytes().cmp(b.as_encoded_bytes()));
    for name in names {
        let Some(name_str) = name.to_str() else {
            return Err(Trouble::BadPath(root.join(&name).to_string_lossy().into_owned()));
        };
        let rel = if prefix.is_empty() {
            name_str.to_string()
        } else {
            format!("{prefix}/{name_str}")
        };
        let path = root.join(&name);
        let meta = std::fs::symlink_metadata(&path).map_err(|e| Trouble::Io(rel.clone(), format!("read metadata {}: {e}", path.display())))?;
        if meta.file_type().is_symlink() {
            return Err(Trouble::BadPath(rel));
        }
        if meta.is_dir() {
            gather(&path, &rel, out)?;
        } else if meta.is_file() {
            let bytes = std::fs::read(&path).map_err(|e| Trouble::Io(rel.clone(), format!("read {}: {e}", path.display())))?;
            out.push((rel, bytes));
        } else {
            return Err(Trouble::BadPath(rel));
        }
    }
    Ok(())
}
