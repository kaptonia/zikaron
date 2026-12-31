mod common;

use common::*;

#[cfg(unix)]
#[test]
fn a_file_that_could_not_be_kept_is_said_and_never_signed() {
    use std::os::unix::fs::PermissionsExt;
    let r = root("unkept");
    let mut h = hand_with_a_ledger(&r);
    let before = rows(&mut h).len();
    let shut = |mode: u32| std::fs::set_permissions(r.join("originals"), std::fs::Permissions::from_mode(mode)).expect("mode");
    shut(0o500);
    let id = bring(&mut h, "shot", "shot", "a.jpg", &photo(1, 5_000));
    quiet(&mut h);
    let v = record(&mut h);
    let one = items(&v).remove(0);
    assert_eq!(text(&one, "state"), "bad", "{one:?}");
    assert!(!on(&v, "can"), "the key stays off");
    assert!(ask(&mut h, r#"{"do":"RecordWork","note":"","files":[""]}"#).member("applied").and_then(|a| a.as_str()) == Some(""));
    assert_eq!(rows(&mut h).len(), before, "victim: a record on the ledger whose original exists nowhere");
    shut(0o700);
    assert!(h.keep_again(id), "the photo is still in the inbox");
    quiet(&mut h);
    assert_eq!(text(&items(&record(&mut h))[0], "state"), "ready", "and is kept the second time");
    write(&mut h, "");
    assert_eq!(rows(&mut h).len(), before + 1);

    let full = h.keep_open("big.mov", "file", false, 900).expect("an item");
    h.keep_fail(full, "space", "write failed: No space left on device (os error 28)").expect("told");
    let v = record(&mut h);
    let bad = items(&v)[0].member("bad").cloned().expect("bad");
    assert_eq!((text(&bad, "kind"), text(&bad, "what")), ("space", app::lang::t(app::lang::Key::KeepFull)));
    assert!(!h.keep_again(full), "nothing here to keep again: the host copies it anew");
    h.keep_end().expect("closed");
    assert!(items(&record(&mut h)).is_empty());

    let dir = std::path::PathBuf::from(h.room("pick").expect("a room")).join("code");
    std::fs::create_dir_all(dir.join(".git")).expect("a repository");
    let repo = h.keep_open("code", "file", true, 0).expect("an item");
    h.keep(repo, &dir.display().to_string()).expect("handed over");
    quiet(&mut h);
    let bad = items(&record(&mut h))[0].member("bad").cloned().expect("bad");
    assert_eq!((text(&bad, "kind"), text(&bad, "raw")), ("odd", "code/.git"));
    let _ = std::fs::remove_dir_all(&r);
}
