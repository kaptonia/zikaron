mod common;

use common::*;
use std::sync::Arc;

const KEY: &str = "0x4c0883a69102937d6231471b5dbb6204fe5129617082792ae468d01a3f362318";

fn backed(e: &zikaron_mobile::Engine) -> String {
    let v = snap(e, "settings");
    let keys = v.member("shown").and_then(|s| s.member("keys")).cloned().expect("keys");
    text(keys.member("backup").expect("a backup line"), "kind").to_string()
}

#[test]
fn a_key_file_made_on_import_or_later_is_recorded_only_once_the_host_stored_it() {
    let r = root("key");
    let told = Arc::new(Heard::default());
    let e = start(&r, &told);
    assert!(ok(&act(&e, &format!(r#"{{"do":"SetPin","pin":"{PIN}","again":"{PIN}"}}"#))));
    settle(&e);
    let dir = e.room("out".to_string()).expect("a room");
    let bring = format!(r#"{{"do":"ImportIdentity","key":"{KEY}","keyfile":{{"password":"file-pass-123","again":"file-pass-123","dir":"{dir}"}},"seat":"author","label":"k","network":"custom"}}"#);
    let got = act(&e, &bring);
    assert!(ok(&got), "{got:?}");
    settle(&e);
    assert_eq!(identities(&e).len(), 1);
    let made = e.key_waiting().expect("asked").expect("the file made on import waits for the host");
    assert!(made.starts_with(&dir) && std::path::Path::new(&made).exists());
    assert_eq!(backed(&e), "warn", "victim: one whose only key file went with the outbox, told it was exported");
    hush(&told);
    e.key_stored(false).expect("cancelled");
    settle(&e);
    assert!(!std::path::Path::new(&made).exists() && heard(&told).contains(app::lang::t(app::lang::Key::BackupNotStored)));
    assert_eq!(backed(&e), "warn", "not stored: the register holds nothing");
    let dir = e.room("out".to_string()).expect("a room");
    let again = act(&e, &format!(r#"{{"do":"BackupKey","pin":"{PIN}","password":"file-pass-123","again":"file-pass-123","dir":"{dir}"}}"#));
    assert!(ok(&again), "{again:?}");
    settle(&e);
    let made = e.key_waiting().expect("asked").expect("made again");
    assert_eq!(backed(&e), "warn");
    e.key_stored(true).expect("stored");
    settle(&e);
    assert_eq!(backed(&e), "ok", "victim: one who just stored the file, told in red it is gone");
    assert!(!std::path::Path::new(&made).exists(), "the staged copy goes once it is stored");
    assert!(e.key_stored(true).is_err(), "taken once");
    let _ = std::fs::remove_dir_all(&r);
}
