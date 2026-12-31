mod common;

use common::*;

#[test]
fn originals_outlive_a_new_master_key_and_a_restore_here_and_ride_in_no_backup() {
    let r = root("master");
    let mut h = hand_with_a_ledger(&r);
    let jpeg = photo(9, 70_000);
    bring(&mut h, "pick", "album", "a.jpg", &jpeg);
    quiet(&mut h);
    write(&mut h, "");
    let kept = sealed(&r);
    let bytes = std::fs::read(&kept[0]).expect("read");
    let there = |h: &app::handset::Hand| h.opener(&sha(&jpeg)).expect("there").bytes().expect("opens");

    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"ImportIdentity","words":"{WORDS}","seat":"author","label":"second","network":"custom"}}"#))));
    quiet(&mut h);
    let second = h.shell.identities.as_ref().and_then(|x| x.rows.iter().find(|x| x.label == "second")).map(|x| x.id.clone()).expect("the second identity");
    let index = r.join("home/.zikaron-desk.d/records/originals.json");
    let was = std::fs::read(&index).expect("the index");
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"SetPrimary","id":"{second}","pin":"{PIN}"}}"#))));
    let said = quiet(&mut h);
    assert!(h.shell.primary.as_ref().is_some_and(|(p, _)| p.eq_ignore_ascii_case(&second)), "{said:?}");
    assert_ne!(std::fs::read(&index).expect("the index"), was, "the index is sealed again under the new master key");
    assert_eq!((sealed(&r), std::fs::read(&kept[0]).expect("read")), (kept.clone(), bytes.clone()), "and not one byte of an original moved");
    assert_eq!(there(&h), jpeg, "victim: one who changed the primary identity and lost every photo");

    let out = h.room("out").expect("a room");
    let made = app::backup::export(std::path::Path::new(&out), "backup-pass-1", 1_700_000_000).expect("a backup");
    let carried = app::backup::carries(&made.path, "backup-pass-1").expect("opens");
    assert!(!carried.is_empty() && carried.iter().all(|c| c.rel != app::originals::rel()), "victim: one whose older app refuses the whole backup for a member it does not know");
    let path = made.path.display().to_string();
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"RestoreBackup","path":"{path}","password":"backup-pass-1","how":"settings","pin":"{PIN}"}}"#))));
    quiet(&mut h);
    assert_eq!(there(&h), jpeg, "restored on this phone while open: the originals stay readable");
    assert_eq!(sealed(&r), kept);

    assert!(ok(&ask(&mut h, r#"{"do":"Lock"}"#)));
    quiet(&mut h);
    let picked = std::path::PathBuf::from(h.room("pick").expect("a room")).join("b.zikaron");
    std::fs::write(&picked, std::fs::read(&made.path).unwrap_or_default()).expect("copied");
    let a = ask(&mut h, &format!(r#"{{"do":"RestoreBackup","path":"{}","password":"backup-pass-1","how":"locked","pin":"{PIN}","again":"{PIN}"}}"#, picked.display()));
    assert!(ok(&a), "{a:?}");
    quiet(&mut h);
    assert!(h.shell.unlocked(), "restored from the lock");
    assert!(h.opener(&sha(&jpeg)).is_err(), "the old master key is gone, and the sentence before the restore says so");
    assert_eq!(sealed(&r), kept, "nothing is deleted for it");
    let _ = std::fs::remove_dir_all(&r);
}
