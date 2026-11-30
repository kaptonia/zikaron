use crate::codes::Reason;
use crate::out::{self, Said};
use std::io::Read;
use std::path::Path;

pub const CAP: u64 = 4096;

pub struct Secret(String);

impl Secret {
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        zikaron_os::wipe_string(&mut self.0);
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Secret({} bytes)", self.0.len())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unread {
    Missing,
    Open,
    TooLong,
    NotUtf8,
}

impl Unread {
    pub fn reason(self) -> (Reason, Said) {
        match self {
            Unread::Missing => (Reason::Unreadable, Said::Unreadable),
            Unread::Open => (Reason::Key, Said::SecretFileOpen),
            Unread::TooLong => (Reason::Key, Said::SecretTooLong),
            Unread::NotUtf8 => (Reason::Key, Said::NotUtf8),
        }
    }
}

pub fn read(path: &Path) -> Result<Secret, Unread> {
    if !std::fs::metadata(path).map(|m| m.is_file()).unwrap_or(false) {
        return Err(Unread::Missing);
    }
    match zikaron_os::is_owner_only(path) {
        Ok(true) => {}
        Ok(false) => return Err(Unread::Open),
        Err(_) => return Err(Unread::Missing),
    }
    let mut bytes = Vec::new();
    if std::fs::File::open(path).and_then(|f| f.take(CAP + 1).read_to_end(&mut bytes)).is_err() {
        zikaron_os::wipe(&mut bytes);
        return Err(Unread::Missing);
    }
    if bytes.len() as u64 > CAP {
        zikaron_os::wipe(&mut bytes);
        return Err(Unread::TooLong);
    }
    let cut = if bytes.ends_with(b"\r\n") {
        2
    } else if bytes.ends_with(b"\n") {
        1
    } else {
        0
    };
    let keep = bytes.len() - cut;
    bytes[keep..].fill(0);
    bytes.truncate(keep);
    match String::from_utf8(bytes) {
        Ok(text) => Ok(Secret(text)),
        Err(e) => {
            let mut b = e.into_bytes();
            zikaron_os::wipe(&mut b);
            Err(Unread::NotUtf8)
        }
    }
}

pub fn need(path: &str) -> Secret {
    match read(Path::new(path)) {
        Ok(s) => s,
        Err(why) => {
            let (reason, said) = why.reason();
            out::misuse(reason, out::typed(path), said)
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Put<E> {
    Exists,
    Refused(E),
    Unwritten(String),
}

pub fn put_after<T, E>(path: &Path, store: impl FnOnce() -> Result<(T, Vec<u8>), E>) -> Result<T, Put<E>> {
    if std::fs::symlink_metadata(path).is_ok() {
        return Err(Put::Exists);
    }
    let (kept, mut bytes) = store().map_err(Put::Refused)?;
    let landed = zikaron_glue::landing::land_bytes_for(zikaron_glue::landing::Readers::Owner, path, &bytes);
    zikaron_os::wipe(&mut bytes);
    match landed {
        Ok(()) => Ok(kept),
        Err(_) => Err(Put::Unwritten(path.display().to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("zk-secretfile-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        d
    }

    fn laid(dir: &Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let p = dir.join(name);
        zikaron_glue::landing::land_bytes_for(zikaron_glue::landing::Readers::Owner, &p, bytes).expect("laid owner-only");
        p
    }

    #[test]
    fn a_secret_file_is_read_owner_only_one_line_end_off_within_its_cap() {
        let d = scratch("read");
        let words = "abandon ability able about above absent absorb abstract absurd abuse access accident";
        assert_eq!(read(&laid(&d, "one", format!("{words}\n").as_bytes())).expect("read").expose(), words, "one line end off");
        assert_eq!(read(&laid(&d, "crlf", b"pass\r\n")).expect("read").expose(), "pass", "a CRLF is one line end");
        assert_eq!(read(&laid(&d, "two", b"pass\n\n")).expect("read").expose(), "pass\n", "only one");
        assert_eq!(read(&laid(&d, "spaces", b"  pass  ")).expect("read").expose(), "  pass  ", "spaces are the secret's own");
        assert_eq!(read(&laid(&d, "bare", b"pass")).expect("read").expose(), "pass");
        assert_eq!(read(&laid(&d, "cap", &vec![b'a'; CAP as usize])).expect("read").expose().len(), CAP as usize, "at the cap");
        assert_eq!(read(&laid(&d, "over", &vec![b'a'; CAP as usize + 1])).err(), Some(Unread::TooLong), "past the cap");
        assert_eq!(read(&laid(&d, "bytes", &[0xff, 0xfe])).err(), Some(Unread::NotUtf8));
        assert_eq!(read(&d.join("absent")).err(), Some(Unread::Missing));
        assert_eq!(read(&d).err(), Some(Unread::Missing), "a folder is no file");
        let s = read(&laid(&d, "debug", b"hunter2-secret")).expect("read");
        assert!(!format!("{s:?}").contains("hunter2"), "its debug form keeps the text out");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn a_secret_file_others_can_read_is_refused_unread() {
        use std::os::unix::fs::PermissionsExt;
        let d = scratch("open");
        let p = laid(&d, "open", b"hunter2-secret\n");
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).expect("open to others");
        assert_eq!(read(&p).err(), Some(Unread::Open));
        assert_eq!(Unread::Open.reason(), (Reason::Key, Said::SecretFileOpen));
        for w in [Unread::Missing, Unread::Open, Unread::TooLong, Unread::NotUtf8] {
            let (zh, en) = w.reason().1.words();
            assert!(!zh.contains("hunter2") && !en.contains("hunter2") && !format!("{w:?}").contains("hunter2"));
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_secret_lands_owner_only_only_after_it_is_stored_and_never_over_a_file() {
        let d = scratch("put");
        let at = d.join("words.txt");
        let stored = std::cell::Cell::new(0);
        let got = put_after(&at, || {
            stored.set(stored.get() + 1);
            Ok::<_, String>(("id-1", b"hunter2 words\n".to_vec()))
        });
        assert_eq!(got, Ok("id-1"));
        assert_eq!(std::fs::read(&at).expect("landed"), b"hunter2 words\n");
        assert!(zikaron_os::is_owner_only(&at).expect("perms"), "owner-only");
        let again = put_after(&at, || {
            stored.set(stored.get() + 1);
            Ok::<_, String>(("id-2", b"other".to_vec()))
        });
        assert_eq!(again, Err(Put::Exists), "a file there: refused");
        assert_eq!(stored.get(), 1, "and nothing was stored for it");
        assert_eq!(std::fs::read(&at).expect("kept"), b"hunter2 words\n", "the file is left as it was");
        let refused_at = d.join("refused.txt");
        let refused = put_after(&refused_at, || Err::<(&str, Vec<u8>), _>("vault said no".to_string()));
        assert_eq!(refused, Err(Put::Refused("vault said no".to_string())));
        assert!(!refused_at.exists(), "not stored: not written");
        let nowhere = d.join("no-folder").join("words.txt");
        match put_after(&nowhere, || Ok::<_, String>(("id-3", b"hunter2".to_vec()))) {
            Err(Put::Unwritten(p)) => assert!(!p.contains("hunter2") && p.contains("no-folder"), "it names the place, not the text"),
            other => panic!("unwritable: {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
