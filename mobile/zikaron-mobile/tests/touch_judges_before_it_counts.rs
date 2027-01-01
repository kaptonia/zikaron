mod common;

use common::*;
use std::sync::Arc;

#[test]
fn a_touch_after_the_idle_time_locks_first_and_only_then_counts_as_the_last_touch() {
    let r = root("touch");
    let heard = Arc::new(Heard::default());
    let e = start(&r, &heard);
    set_up(&e);
    assert!(ok(&act(&e, r#"{"do":"SetAutoLock","on":true,"secs":60}"#)));
    settle(&e);
    let t0 = now_ms();
    assert!(!e.touch(t0).expect("touch"), "a touch inside the idle time does not lock");
    assert!(!e.touch(t0 + 59_000).expect("touch"), "59 seconds after the last touch is still inside");
    assert_eq!(text(&snap(&e, "vault"), "vault"), "open");
    assert!(e.touch(t0 + 59_000 + 61_000).expect("touch"), "the first touch past the idle time locks, judged on the touch before it");
    assert_eq!(text(&snap(&e, "vault"), "vault"), "locked");
    assert_eq!(e.gate_card(false, false).expect("card"), "passcode");
    assert_eq!(e.gate_card(true, false).expect("card"), "recover", "a words primary recovers by words");
    heard.turned.lock().unwrap().clear();
    assert!(ok(&act(&e, &format!(r#"{{"do":"Unlock","pin":"{PIN}"}}"#))));
    settle(&e);
    let said = heard.turned.lock().unwrap().join("\n");
    assert!(said.contains(r#""applied":"Unlocked""#), "the landed task's outcome goes out with the turn: {said}");
    assert_eq!(e.gate_card(false, false).expect("card"), "none");
    let _ = std::fs::remove_dir_all(&r);
}
