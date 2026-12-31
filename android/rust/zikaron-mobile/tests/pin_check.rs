mod common;

use common::*;
use zikaron::json::Value;
use std::sync::Arc;

fn tries(e: &zikaron_mobile::Engine) -> u64 {
    match snap(e, "vault").member("triesLeft") {
        Some(Value::Int(n)) => *n,
        other => panic!("tries left: {other:?}"),
    }
}

fn check(e: &zikaron_mobile::Engine, heard: &Heard, pin: &str) -> String {
    heard.turned.lock().unwrap().clear();
    e.check_pin(pin.to_string()).expect("the check starts");
    settle(e);
    heard.turned.lock().unwrap().iter().find(|t| t.contains("\"pin\":{")).cloned().unwrap_or_default()
}

#[test]
fn a_checked_pin_counts_wrong_tries_clears_on_the_right_one_and_locks_out_at_the_limit() {
    let r = root("pin");
    let heard = Arc::new(Heard::default());
    let e = start(&r, &heard);
    set_up(&e);
    assert_eq!(tries(&e), 5);
    e.check_pin(WRONG.to_string()).expect("the check starts");
    assert!(e.check_pin(WRONG.to_string()).is_err(), "one check at a time");
    settle(&e);
    assert_eq!(tries(&e), 4, "only the one that ran was counted");
    assert!(check(&e, &heard, PIN).contains("\"ok\":true"));
    assert_eq!(tries(&e), 5);
    assert!(check(&e, &heard, WRONG).contains("\"ok\":false"));
    assert_eq!(tries(&e), 4, "a wrong pin is counted");
    assert!(check(&e, &heard, WRONG).contains("\"left\":3"));
    assert_eq!(tries(&e), 3);
    assert!(check(&e, &heard, PIN).contains("\"ok\":true"));
    assert_eq!(tries(&e), 5, "the right pin clears the count");
    assert_eq!(text(&snap(&e, "vault"), "vault"), "open", "checking never locks a right pin");
    for left in (1..5).rev() {
        check(&e, &heard, WRONG);
        assert_eq!(tries(&e), left);
        assert!(matches!(snap(&e, "vault").member("unlocked"), Some(Value::Bool(true))), "still open with {left} left");
    }
    let last = check(&e, &heard, WRONG);
    assert!(last.contains("\"vault\":\"locked-out\""), "{last}");
    assert!(matches!(snap(&e, "vault").member("unlocked"), Some(Value::Bool(false))), "the shell follows the keybox down");
    assert!(e.check_pin(PIN.to_string()).is_ok());
    settle(&e);
    assert_eq!(text(&snap(&e, "vault"), "vault"), "locked-out", "no way around the door once it is out");
    let unlock = act(&e, &format!(r#"{{"do":"Unlock","pin":"{PIN}"}}"#));
    settle(&e);
    assert_eq!(text(&snap(&e, "vault"), "vault"), "locked-out", "{unlock:?}");
    let _ = std::fs::remove_dir_all(&r);
}
