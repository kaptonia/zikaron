use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

pub const E_NOT_A_ROOM: &str = "E_APP_PHONE_NOT_A_ROOM";

const HOME: &str = "home";
const OUTBOX: &str = "outbox";
const KEPT: &str = "kept";
const PICKED: &str = "inbox/pick";
const SHARED: &str = "inbox/share";
const SHOT: &str = "inbox/shot";

const ORIGINALS: &str = "originals";

const UPSTREAMS: &str = "kept/up";

const CLEARED: [&str; 4] = [PICKED, SHARED, SHOT, OUTBOX];

const OPENED: [&str; 3] = ["zikaron-opened-", "zikaron-sealing-", "zikaron-kit-"];

pub fn clear_opened(temp: &Path) {
    for e in std::fs::read_dir(temp).into_iter().flatten().flatten() {
        if OPENED.iter().any(|p| e.file_name().to_string_lossy().starts_with(p)) {
            let at = e.path();
            let _ = if e.file_type().is_ok_and(|t| t.is_dir()) { std::fs::remove_dir_all(&at) } else { std::fs::remove_file(&at) };
        }
    }
}

#[derive(Clone, Debug)]
pub struct Rooms {
    root: PathBuf,
}

fn not_a_room(what: &str) -> String {
    format!("{E_NOT_A_ROOM} \u{b7} {what}")
}

fn failed(at: &Path, e: std::io::Error) -> String {
    format!("{}: {e}", at.display())
}

impl Rooms {
    pub fn under(root: &str) -> Result<Rooms, String> {
        let p = Path::new(root);
        if root.is_empty() || !p.is_absolute() {
            return Err(format!("the app's folder must be an absolute path, not {root:?}"));
        }
        Ok(Rooms { root: p.to_path_buf() })
    }

    pub fn home(&self) -> PathBuf {
        self.root.join(HOME)
    }

    pub fn outbox(&self) -> PathBuf {
        self.root.join(OUTBOX)
    }

    pub fn kept(&self) -> PathBuf {
        self.root.join(KEPT)
    }

    pub fn originals(&self) -> PathBuf {
        self.root.join(ORIGINALS)
    }

    pub fn settle(&self) -> Result<(), String> {
        for d in CLEARED {
            let at = self.root.join(d);
            match std::fs::remove_dir_all(&at) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(failed(&at, e)),
                _ => {}
            }
        }
        for d in [HOME, KEPT, UPSTREAMS, ORIGINALS].into_iter().chain(CLEARED) {
            let at = self.root.join(d);
            std::fs::create_dir_all(&at).map_err(|e| failed(&at, e))?;
        }
        Ok(())
    }

    pub fn room(&self, kind: &str) -> Result<String, String> {
        let base = self.root.join(match kind {
            "pick" => PICKED,
            "share" => SHARED,
            "shot" => SHOT,
            "out" => OUTBOX,
            "up" => UPSTREAMS,
            other => return Err(not_a_room(other)),
        });
        let mut n = 1u64;
        loop {
            let at = base.join(n.to_string());
            match std::fs::create_dir(&at) {
                Ok(()) => return Ok(at.display().to_string()),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(e) => return Err(failed(&at, e)),
            }
        }
    }

    fn room_of(&self, path: &Path) -> Option<PathBuf> {
        CLEARED.iter().chain([&UPSTREAMS]).map(|d| self.root.join(d)).find_map(|base| {
            let mut rest = path.strip_prefix(&base).ok()?.components();
            let Some(Component::Normal(first)) = rest.next() else { return None };
            rest.all(|c| matches!(c, Component::Normal(_))).then(|| base.join(first))
        })
    }

    pub fn done(&self, path: &str) -> Result<(), String> {
        let at = self.room_of(Path::new(path)).ok_or_else(|| not_a_room(path))?;
        let gone = match std::fs::symlink_metadata(&at) {
            Ok(m) if m.is_dir() => std::fs::remove_dir_all(&at),
            Ok(_) => std::fs::remove_file(&at),
            Err(e) => Err(e),
        };
        match gone {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(failed(&at, e)),
            _ => Ok(()),
        }
    }

    pub fn upstreams(&self) -> BTreeSet<OsString> {
        std::fs::read_dir(self.root.join(UPSTREAMS)).into_iter().flatten().flatten().map(|e| e.file_name()).collect()
    }

    pub fn drop_upstream(&self, room: &std::ffi::OsStr) -> Result<(), String> {
        self.done(&self.root.join(UPSTREAMS).join(room).display().to_string())
    }

    pub fn goes_out(&self, path: &str) -> bool {
        Path::new(path).starts_with(self.outbox())
    }

    pub fn brings_in(&self, path: &str) -> bool {
        let p = Path::new(path);
        self.room_of(p).is_some_and(|room| room != p && !room.starts_with(self.outbox()))
    }

    pub fn holds(&self, path: &str) -> bool {
        Path::new(path).starts_with(&self.root)
    }
}

pub fn upstream_room(given: &str) -> Option<OsString> {
    let parts: Vec<Component<'_>> = Path::new(given).components().collect();
    let base: Vec<Component<'_>> = Path::new(UPSTREAMS).components().collect();
    let at = parts.windows(base.len()).rposition(|w| w == base)?;
    match parts.get(at + base.len()) {
        Some(Component::Normal(room)) => Some(room.to_os_string()),
        _ => None,
    }
}

pub fn hashed(file: &Path) -> Option<(String, String)> {
    let size = crate::anchorx::file_size(file)?;
    let digest = crate::anchorx::file_digest_until(file, &|| true).ok()?;
    Some((zikaron::hexfmt::encode(&digest), crate::shown::words::size_say(size)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rooms(tag: &str) -> (PathBuf, Rooms) {
        let root = std::env::temp_dir().join(format!("zm-files-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let r = Rooms::under(&root.display().to_string()).expect("an absolute folder");
        r.settle().expect("settled");
        (root, r)
    }

    fn listed(root: &Path) -> Vec<String> {
        fn walk(at: &Path, root: &Path, out: &mut Vec<String>) {
            for e in std::fs::read_dir(at).expect("a folder").flatten() {
                let p = e.path();
                out.push(p.strip_prefix(root).expect("under it").iter().map(|x| x.to_string_lossy()).collect::<Vec<_>>().join("/"));
                if p.is_dir() && !p.is_symlink() {
                    walk(&p, root, out);
                }
            }
        }
        let mut out = Vec::new();
        walk(root, root, &mut out);
        out.sort();
        out
    }

    #[test]
    fn each_room_is_new_and_a_start_empties_what_came_in_and_went_out_and_nothing_else() {
        let (root, r) = rooms("start");
        assert!(Rooms::under("relative").is_err() && Rooms::under("").is_err());
        for kind in ["pick", "share", "shot", "out"] {
            let (a, b) = (r.room(kind).expect(kind), r.room(kind).expect(kind));
            assert_ne!(a, b, "two hand-ins never share a folder");
            assert!(std::fs::read_dir(&a).expect("made").next().is_none());
            std::fs::write(Path::new(&a).join("a file.txt"), b"x").expect("written");
        }
        assert_eq!(r.room("home"), Err("E_APP_PHONE_NOT_A_ROOM \u{b7} home".to_string()));
        for keeps in ["home/ledger", "kept/mirror", "originals/sealed"] {
            std::fs::write(root.join(keeps), b"x").expect("written");
        }
        r.settle().expect("started again");
        assert_eq!(listed(&root), ["home", "home/ledger", "inbox", "inbox/pick", "inbox/share", "inbox/shot", "kept", "kept/mirror", "kept/up", "originals", "originals/sealed", "outbox"], "victim: the ledger or a recorded original gone at the next start, or a photo that was never recorded left in the clear");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn done_removes_that_room_and_never_anything_outside_the_inboxes_and_the_outbox() {
        let (root, r) = rooms("done");
        std::fs::write(root.join("home/ledger"), b"x").expect("written");
        std::fs::write(root.join("kept/mirror"), b"x").expect("written");
        std::fs::write(root.join("originals/sealed"), b"x").expect("written");
        let sealed = root.join("originals/sealed").display().to_string();
        let (gone, stays) = (r.room("pick").expect("a room"), r.room("pick").expect("a room"));
        std::fs::create_dir_all(Path::new(&gone).join("folder/deeper")).expect("a folder copied in");
        let before = listed(&root);
        let up = format!("{stays}/../../../{HOME}/ledger");
        let inside = format!("{gone}/../../../home");
        for refused in ["", "/", "relative", &root.display().to_string(), &r.home().display().to_string(), &format!("{}/ledger", r.home().display()), &r.kept().display().to_string(), &format!("{}/mirror", r.kept().display()), &format!("{}/up", r.kept().display()), &r.outbox().display().to_string(), &root.join("inbox").display().to_string(), &root.join("inbox/pick").display().to_string(), &sealed, &up, &inside, &format!("{}-other/1", root.join("inbox/pick").display())] {
            assert_eq!(r.done(refused), Err(format!("E_APP_PHONE_NOT_A_ROOM \u{b7} {refused}")), "victim: the ledger on the phone, deleted by a path that came back wrong");
        }
        assert_eq!(listed(&root), before, "not one byte moved");
        assert_eq!(r.done(&format!("{gone}/folder/deeper")), Ok(()), "any path inside names its room");
        assert!(!Path::new(&gone).exists() && Path::new(&stays).exists());
        assert_eq!(r.done(&gone), Ok(()), "twice is no trouble");
        let shot = r.room("shot").expect("a room");
        assert!(r.brings_in(&format!("{shot}/a.jpg")) && !r.brings_in(&shot) && !r.brings_in(&sealed) && !r.brings_in(&up));
        assert_eq!(r.done(&format!("{shot}/a.jpg")), Ok(()), "a photo kept is let go of with its folder");
        assert!(!Path::new(&shot).exists());
        let out = r.room("out").expect("a room");
        assert!(!r.brings_in(&format!("{out}/a")), "what goes out is not taken in");
        assert_eq!(r.done(&out), Ok(()));
        assert!(!Path::new(&out).exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_start_clears_what_was_opened_and_nothing_beside_it() {
        let temp = std::env::temp_dir().join(format!("zm-opened-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp);
        for d in ["zikaron-opened-1", "zikaron-sealing-2", "zikaron-kit-3", "share"] {
            std::fs::create_dir_all(temp.join(d)).expect("a folder");
            std::fs::write(temp.join(d).join("plain.zkit"), b"x").expect("written");
        }
        clear_opened(&temp);
        assert_eq!(listed(&temp), ["share", "share/plain.zkit"], "victim: whoever opened a sealed package and had the app killed, its plain copy left in the cache");
        clear_opened(&temp.join("never made"));
        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn a_ledger_given_for_a_grant_stays_where_it_was_put_until_it_is_let_go_of() {
        let (root, r) = rooms("up");
        let up = r.room("up").expect("a room");
        std::fs::write(Path::new(&up).join("MANIFEST.json"), b"x").expect("written");
        r.settle().expect("started again");
        assert!(Path::new(&up).join("MANIFEST.json").is_file(), "victim: a grant whose issuer's ledger is gone the next day");
        assert!(r.brings_in(&format!("{up}/a")) && !r.brings_in(&up));
        assert_eq!(r.done(&up), Ok(()));
        assert!(!Path::new(&up).exists() && root.join(UPSTREAMS).is_dir());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_ledgers_room_is_known_by_its_place_under_whatever_name_the_app_folder_goes() {
        for (given, room) in [
            ("/data/user/0/app/no_backup/kept/up/3/their ledger", Some("3")),
            ("/data/data/app/no_backup/kept/up/3", Some("3")),
            ("/a/kept/up/1/kept/up/7/x", Some("7")),
            ("/a/kept/up", None),
            ("/a/kept/upper/3", None),
            ("/a/kept/up/../3", None),
            ("", None),
        ] {
            assert_eq!(upstream_room(given), room.map(OsString::from), "victim: a grant whose issuer's ledger is taken for one nothing points at: {given}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_link_that_came_in_is_removed_and_what_it_points_at_stays() {
        let (root, r) = rooms("link");
        std::fs::write(root.join("home/ledger"), b"x").expect("written");
        let a = r.room("share").expect("a room");
        std::os::unix::fs::symlink(r.home(), Path::new(&a).join("in")).expect("a link inside");
        std::os::unix::fs::symlink(r.home(), root.join("inbox/share/9")).expect("a link as the room");
        assert_eq!(r.done(&a), Ok(()));
        assert_eq!(r.done(&root.join("inbox/share/9/x").display().to_string()), Ok(()));
        assert!(root.join("home/ledger").exists(), "the ledger behind the link stays");
        assert!(!root.join("inbox/share/9").exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
