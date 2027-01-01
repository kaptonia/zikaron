mod common;

use common::*;

fn role(h: &mut app::handset::Hand, to: &str) {
    assert!(ok(&ask(h, &format!(r#"{{"do":"SwitchRole","to":"{to}"}}"#))));
    quiet(h);
    look(h, "settings", "{}");
    quiet(h);
}

fn round(h: &mut app::handset::Hand, v: &Venue, answers: bool) -> String {
    all_sent(h);
    let mut at = turning(h, r#","newWords":true"#);
    while said(&at, "stage") != "ready" {
        assert!(stepped(h, &at), "{at:?}");
        at = turning(h, r#","newWords":true"#);
    }
    assert_eq!(on(&at, "half"), !answers, "{at:?}");
    let more = match answers {
        false => String::new(),
        true => {
            assert!(on(member(&at, "newWords"), "may"), "{at:?}");
            assert!(ok(&ask(h, r#"{"do":"NewIdentity"}"#)));
            let (all, picks) = (h.shown_words(), h.shell.new_words.as_ref().expect("new words").picks);
            format!(r#","answers":[{}]"#, picks.iter().map(|i| format!(r#"[{i},"{}"]"#, all[*i])).collect::<Vec<_>>().join(","))
        }
    };
    let a = ask(h, &format!(r#"{{"do":"Rotate","step":"begin","source":"new-words"{more}}}"#));
    assert!(ok(&a), "{a:?}");
    quiet(h);
    at = turning(h, "");
    let mut note = said(&at, "wordsNote").to_string();
    while said(&at, "stage") != "done" {
        assert!(stepped(h, &at), "{at:?}");
        at = turning(h, "");
        if !said(&at, "wordsNote").is_empty() {
            note = said(&at, "wordsNote").to_string();
        }
    }
    let _ = v;
    note
}

#[test]
fn the_old_words_are_said_to_be_kept_until_both_sides_left_them() {
    let r = root("oldwords");
    hurried();
    let v = venue();
    let mut h = hand_with_a_ledger(&r);
    in_venue(&mut h, &v);
    role(&mut h, "grantee");
    in_venue(&mut h, &v);
    assert!(ok(&ask(&mut h, r#"{"do":"Genesis","statement":"the other side"}"#)));
    quiet(&mut h);
    all_sent(&mut h);
    role(&mut h, "author");
    let note = round(&mut h, &v, true);
    assert!(note.contains("old recovery words"), "victim: one who throws the old words away while the other side still stands on them: {note}");
    role(&mut h, "grantee");
    let at = turning(&mut h, "");
    assert!(on(&at, "half"), "the new words are not written down a second time: {at:?}");
    round(&mut h, &v, false);
    look(&mut h, "settings", "{}");
    quiet(&mut h);
    let at = turning(&mut h, "");
    assert!(said(&at, "wordsNote").is_empty() && !on(&at, "half"), "{at:?}");
    let _ = std::fs::remove_dir_all(&r);
}
