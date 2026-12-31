mod common;

use common::*;
use std::sync::Arc;
use zikaron::json::Value;

#[test]
fn a_backup_still_in_the_outbox_when_the_app_was_killed_is_no_backup_the_next_time() {
    let r = root("staged");
    let told = Arc::new(Heard::default());
    let e = start(&r, &told);
    set_up(&e);
    let dir = e.room("out".to_string()).expect("a room");
    let made = app::backup::export(std::path::Path::new(&dir), "backup-pass-1", 1_700_000_000).expect("written, and recorded before the host was asked");
    let id = text(&identities(&e)[0], "id").to_string();
    app::register::change(|reg| app::identity::mark(reg, &id, false, true, Some(&format!("{dir}/key.json")))).expect("recorded");
    assert!(app::machine::read().expect("read").backup.is_some());
    assert!(e.quit().expect("quit"));
    drop(e);
    let e = start(&r, &told);
    assert!(!made.path.exists(), "a start empties the outbox");
    assert_eq!(text(&snap(&e, "vault"), "vault"), "locked");
    assert!(ok(&act(&e, &format!(r#"{{"do":"Unlock","pin":"{PIN}"}}"#))));
    settle(&e);
    assert_eq!(snap(&e, "vault").member("backupAt"), None, "victim: one told there is a backup whose file never left the app");
    assert!(app::machine::read().expect("read").backup.is_none());
    let row = app::register::view().expect("view").rows.into_iter().find(|x| x.id == id).expect("the row");
    assert_eq!((row.backed_file, row.backup_at.as_str()), (false, app::identity::NO_BACKUP_AT));
    let picked = e.room("pick".to_string()).expect("a room");
    let at = app::backup::export(std::path::Path::new(&picked), "backup-pass-1", 1_700_000_100).expect("a backup brought in");
    app::machine::update(|m| m.backup = None).expect("cleared");
    let path = at.path.display().to_string();
    let got = act(&e, &format!(r#"{{"do":"RestoreBackup","path":"{path}","password":"backup-pass-1","how":"settings","pin":"{PIN}"}}"#));
    assert!(ok(&got), "{got:?}");
    settle(&e);
    let kept = app::machine::read().expect("read").backup.expect("what was restored is a backup that exists");
    assert_eq!((kept.at, kept.path), (1_700_000_100, at.path.file_name().expect("a name").to_string_lossy().into_owned()), "named, and not by a folder that is emptied");
    assert_eq!(snap(&e, "vault").member("backupAt"), Some(&Value::Int(1_700_000_100)));
    let _ = std::fs::remove_dir_all(&r);
}
