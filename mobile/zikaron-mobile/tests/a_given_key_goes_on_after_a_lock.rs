mod common;

use common::*;

const HER: &str = "0x2da333b436f845d65c9a9d7bea9a819062e3c2ff";

fn turn_to(h: &mut app::handset::Hand, step: &str) -> zikaron::json::Value {
    let a = ask(h, &format!(r#"{{"do":"Rotate","step":"{step}","to":"{HER}"}}"#));
    quiet(h);
    a
}

fn ready(h: &mut app::handset::Hand, want: &str) -> zikaron::json::Value {
    let mut r = turning(h, "");
    for _ in 0..8 {
        if said(&r, "stage") == want {
            break;
        }
        assert!(stepped(h, &r), "{r:?}");
        r = turning(h, "");
    }
    assert_eq!(said(&r, "stage"), want, "{r:?}");
    r
}

#[test]
fn a_ledger_going_to_another_key_goes_on_after_the_phone_was_locked_on_the_way() {
    let r = root("given");
    hurried();
    let v = venue();
    let mut h = hand_with_a_ledger(&r);
    in_venue(&mut h, &v);
    all_sent(&mut h);
    ready(&mut h, "ready");
    let me = h.shell.anchor.expect("a key").hex();
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"Rotate","step":"vet","to":"{me}"}}"#))));
    quiet(&mut h);
    let at = turning(&mut h, "");
    assert!(!said(&at, "vetFailed").is_empty() && said(&at, "vetted").is_empty(), "its own key is no key to hand to: {at:?}");
    assert!(ok(&turn_to(&mut h, "vet")));
    let at = turning(&mut h, "");
    assert_eq!((said(&at, "vetted"), said(&at, "vetFailed")), (HER, ""));
    assert!(ok(&turn_to(&mut h, "hand")));
    let at = turning(&mut h, "");
    assert_eq!(said(&at, "stage"), "write", "one press goes from the address to the declaration on every chain: {at:?}");
    let sent = v.sent().len();

    h = again(h, &r);
    let told = alerts(&mut h);
    assert!(told.iter().any(|a| said(a, "kind") == "turning" && said(a, "go") == "rotate"), "victim: one whose declaration of another key still stands and who is told nothing is left to do: {told:?}");
    let at = ready(&mut h, "declared");
    assert_eq!(said(&at, "to"), HER, "the page knows whom the declaration names: {at:?}");
    assert!(ok(&turn_to(&mut h, "vet")) && ok(&turn_to(&mut h, "hand")));
    let at = turning(&mut h, "");
    assert_eq!(said(&at, "stage"), "write", "victim: one who locked the phone to copy an address and can now only take it back: {at:?}");
    assert_eq!(v.sent().len(), sent, "and pays for no second declaration");
    assert!(stepped(&mut h, &at));
    let at = turning(&mut h, "");
    assert_eq!(said(&at, "handed"), HER);
    assert!(!ok(&ask(&mut h, r#"{"do":"Annotate","subject":"","note":"too late"}"#)), "the ledger is hers to write");
    let _ = std::fs::remove_dir_all(&r);
}
