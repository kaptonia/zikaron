pub use zikaron_ledger::recordcheck::*;

use std::path::Path;

pub fn originals_in_dir(dir: &Path) -> Vec<(String, Option<Vec<u8>>)> {
    crate::extract::originals_in_dir(dir).into_iter().map(|(o, b)| (o.content, b)).collect()
}

pub fn originals_in_pairs(pairs: &[(String, Vec<u8>)]) -> Vec<(String, Option<Vec<u8>>)> {
    crate::extract::originals_in_pairs(pairs).into_iter().map(|(o, b)| (o.content, b)).collect()
}

pub fn loose_at(typed: &str) -> bool {
    let p = Path::new(typed);
    !crate::doorverbs::is_address(typed) && !crate::addressed::is_addressed_at(p) && !crate::container::is_container_at(p) && !p.join(crate::names::MANIFEST).is_file() && matches!(is_record_at(p), Ok(true))
}

pub fn is_record_at(p: &Path) -> std::io::Result<bool> {
    let md = std::fs::metadata(p)?;
    if md.is_dir() {
        return Ok(p.join(crate::names::MANIFEST).is_file() || holds_entry_file(p));
    }
    if !md.is_file() {
        return Ok(false);
    }
    use std::io::Read;
    let mut f = std::fs::File::open(p)?;
    let mut head = [0u8; 64];
    let mut got = 0;
    while got < head.len() {
        match f.read(&mut head[got..])? {
            0 => break,
            n => got += n,
        }
    }
    let head = &head[..got];
    if crate::container::is_container(head) || crate::addressed::is_addressed(head) || crate::sealed::is_sealed(head) {
        return Ok(true);
    }
    let mut bytes = head.iter().copied().chain(std::io::BufReader::new(f).bytes().map_while(Result::ok));
    let white = |b: &u8| matches!(b, b' ' | b'\t' | b'\n' | b'\r');
    if bytes.by_ref().find(|b| !white(b)) != Some(b'{') {
        return Ok(false);
    }
    let first = bytes.by_ref().find(|b| !white(b));
    Ok(first == Some(b'"') && bytes.take(ENTRY_HEAD.len() - 1).eq(ENTRY_HEAD[1..].iter().copied()))
}

const ENTRY_HEAD: &[u8] = b"\"author\"";

fn holds_entry_file(dir: &Path) -> bool {
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        let Ok(listing) = std::fs::read_dir(&at) else { return true };
        for e in listing {
            let Ok(e) = e else { return true };
            let q = e.path();
            let Ok(m) = std::fs::symlink_metadata(&q) else { return true };
            if m.is_dir() {
                stack.push(q);
            } else if m.is_file() && q.file_name().and_then(|n| n.to_str()).and_then(zikaron_store::layout::parse_entry_file).is_some() {
                return true;
            }
        }
    }
    false
}

pub enum Unread<E> {
    Token(zikaron::tokens::Token),
    Io(std::io::Error),
    Sealed(E),
}

pub type EntriesRead<E> = (Vec<Vec<u8>>, Vec<(std::path::PathBuf, Unread<E>)>);

pub fn entries_at<E>(p: &Path, open: &mut dyn FnMut(&Path, &[u8]) -> Result<Vec<u8>, E>) -> Result<EntriesRead<E>, (std::path::PathBuf, std::io::Error)> {
    let mut good: Vec<Vec<u8>> = Vec::new();
    let mut bad: Vec<(std::path::PathBuf, Unread<E>)> = Vec::new();
    let md = std::fs::metadata(p).map_err(|e| (p.to_path_buf(), e))?;
    let mut files: Vec<(std::path::PathBuf, std::path::PathBuf)> = Vec::new();
    if md.is_file() {
        let at = std::fs::canonicalize(p).map_err(|e| (p.to_path_buf(), e))?;
        files.push((p.to_path_buf(), at));
    } else {
        let mut stack = vec![p.to_path_buf()];
        while let Some(at) = stack.pop() {
            let listing = match std::fs::read_dir(&at) {
                Ok(l) => l,
                Err(e) => {
                    bad.push((at, Unread::Io(e)));
                    continue;
                }
            };
            let mut names: Vec<std::path::PathBuf> = listing.filter_map(|e| e.ok().map(|e| e.path())).collect();
            names.sort();
            for q in names {
                let m = match std::fs::symlink_metadata(&q) {
                    Ok(m) => m,
                    Err(e) => {
                        bad.push((q, Unread::Io(e)));
                        continue;
                    }
                };
                if m.is_dir() {
                    stack.push(q);
                    continue;
                }
                if !m.is_file() {
                    continue;
                }
                let name = q.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
                if zikaron_store::layout::parse_entry_file(&name).is_some() {
                    files.push((q.clone(), q));
                }
            }
        }
    }
    for (f, at) in files {
        let bytes = std::fs::read(&at).map_err(|e| (f.clone(), e))?;
        let bytes = if crate::sealed::is_sealed(&bytes) {
            match open(&at, &bytes) {
                Ok(plain) => plain,
                Err(e) => {
                    bad.push((f, Unread::Sealed(e)));
                    continue;
                }
            }
        } else {
            bytes
        };
        match crate::book::check(&bytes) {
            Ok(_) => good.push(bytes),
            Err(t) => bad.push((f, Unread::Token(t))),
        }
    }
    Ok((good, bad))
}
