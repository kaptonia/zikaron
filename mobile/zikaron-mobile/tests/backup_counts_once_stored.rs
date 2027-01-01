mod common;

use common::*;
use std::sync::Arc;
use zikaron::json::Value;

#[track_caller]
fn export(e: &zikaron_mobile::Engine) -> String {
    let dir = e.room("out".to_string()).expect("a room to go out from");
    let a = act(e, &format!(r#"{{"do":"ExportBackup","pin":"{PIN}","password":"backup-pass-1","again":"backup-pass-1","dir":"{dir}"}}"#));
    assert!(ok(&a), "{a:?}");
    settle(e);
    e.backup_waiting().expect("waiting").expect("the landed backup waits for the host to store it")
}

fn recorded(e: &zikaron_mobile::Engine) -> Option<u64> {
    snap(e, "vault").member("backupAt").and_then(Value::as_int)
}

fn step_done(e: &zikaron_mobile::Engine) -> bool {
    let w = snap(e, "wizard");
    let steps = w.member("shown").and_then(|s| s.member("steps")).and_then(Value::as_arr).cloned().expect("steps");
    on(steps.last().expect("the backup step"), "done")
}

#[test]
fn a_backup_is_recorded_only_once_the_host_stored_it() {
    let r = root("backup");
    let told = Arc::new(Heard::default());
    let e = start(&r, &told);
    set_up(&e);
    assert!(e.backup_stored(true).is_err(), "nothing waits before an export");
    hush(&told);
    let first = export(&e);
    assert!(std::path::Path::new(&first).exists(), "the staged file is there for the host to store");
    assert_eq!(recorded(&e), None, "landed but not stored: no backup is recorded");
    assert!(!step_done(&e), "the first-run backup step stays open until the host says it stored the file");
    let name = std::path::Path::new(&first).file_name().expect("a name").to_string_lossy().into_owned();
    let made = app::lang::fill1(app::lang::Key::SaidBackupMade, &name);
    assert!(!heard(&told).contains(&made), "victim: one told a backup was exported who has none: {}", heard(&told));
    e.backup_stored(true).expect("stored");
    let at = recorded(&e).expect("stored: now it is the last backup");
    assert!(step_done(&e), "and the step is done");
    settle(&e);
    assert!(heard(&told).contains(&made), "and now it is said: {}", heard(&told));
    let settings = e.snapshot("settings".to_string(), String::new()).expect("settings");
    assert!(settings.contains(&name) && !settings.contains(&r.display().to_string().replace('/', "\\/")) && !settings.contains(&first), "the folder inside the app is not shown: {settings}");
    e.done(first.clone()).expect("the staged copy is let go");
    assert!(!std::path::Path::new(&first).exists());
    let dropped = export(&e);
    assert_eq!(recorded(&e), Some(at), "a second export that has not been stored leaves the last stored one");
    hush(&told);
    e.backup_stored(false).expect("cancelled");
    assert_eq!(recorded(&e), Some(at), "a cancelled store records nothing");
    assert!(!std::path::Path::new(&dropped).exists(), "the staged copy is not left behind");
    settle(&e);
    assert!(heard(&told).contains(app::lang::t(app::lang::Key::BackupNotStored)), "the cancel is said: {}", heard(&told));
    assert!(e.backup_stored(false).is_err(), "taken once");
    let locked = export(&e);
    assert!(ok(&act(&e, r#"{"do":"Lock"}"#)));
    settle(&e);
    assert_eq!(e.gate_card(false, true).expect("card"), "reseal");
    e.backup_stored(true).expect("the host answers while the app is locked");
    assert_eq!(e.backup_waiting().expect("asked"), None);
    assert!(ok(&act(&e, &format!(r#"{{"do":"Unlock","pin":"{PIN}"}}"#))));
    settle(&e);
    assert!(recorded(&e).is_some_and(|x| x >= at) && heard(&told).contains(&std::path::Path::new(&locked).file_name().expect("a name").to_string_lossy().into_owned()), "victim: one whose phone locked under the save panel, told the backup saved there does not exist: {}", heard(&told));
    export(&e);
    drop(e);
    let _ = std::fs::remove_dir_all(&r);
}
