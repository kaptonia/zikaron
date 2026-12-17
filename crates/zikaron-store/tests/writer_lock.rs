#[cfg(unix)]
use zikaron_store::LedgerDir;

#[cfg(unix)]
fn scratch(tag: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("zk-store-lock-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("a scratch place");
    p
}

#[cfg(unix)]
fn names(dir: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).expect("listed").filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

#[cfg(unix)]
#[test]
fn a_writer_locks_the_folder_itself_and_lays_no_file_inside_or_beside_it() {
    let base = scratch("held");
    let l = LedgerDir::open_or_create(base.join("书 ledger")).expect("a ledger");
    let (beside, inside) = (names(&base), names(l.root()));
    let held = l.hold();
    assert!(held.holds(), "the lock is taken");
    let other = std::fs::File::open(l.root()).expect("the folder");
    assert!(!zikaron_os::lock_now(&other), "a second writer cannot take the folder while the first holds it");
    assert_eq!((names(&base), names(l.root())), (beside.clone(), inside.clone()), "no name added beside the folder or in it");
    drop(held);
    assert!(zikaron_os::lock_now(&other), "let go: the next writer takes it");
    let _ = std::fs::remove_dir_all(&base);
}

#[cfg(unix)]
#[test]
fn a_parent_that_cannot_be_written_still_lets_the_folder_be_locked() {
    let base = scratch("shut");
    let l = LedgerDir::open_or_create(base.join("ledger")).expect("a ledger");
    {
        let mut p = std::fs::metadata(&base).expect("its mode").permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&base, p).expect("shut");
    }
    let held = l.hold();
    let other = std::fs::File::open(l.root()).expect("the folder");
    let blocked = !zikaron_os::lock_now(&other);
    drop(held);
    {
        let mut p = std::fs::metadata(&base).expect("its mode").permissions();
        p.set_readonly(false);
        std::fs::set_permissions(&base, p).expect("open again");
    }
    assert!(blocked, "the folder itself is locked whatever its parent allows");
    let _ = std::fs::remove_dir_all(&base);
}
