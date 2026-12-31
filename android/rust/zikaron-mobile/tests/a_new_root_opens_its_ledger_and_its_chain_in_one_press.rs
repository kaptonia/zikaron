mod common;

use common::*;
use zikaron::json::Value;

fn flow(h: &mut app::handset::Hand) -> Value {
    look(h, "persona", r#"{"card":"reroot"}"#);
    quiet(h);
    look(h, "persona", r#"{"card":"reroot"}"#)
}

fn reread(h: &mut app::handset::Hand, v: &Venue) {
    v.grows(4);
    for what in ["FaceReread", "FaceBooks"] {
        ask(h, &format!(r#"{{"do":"{what}"}}"#));
        quiet(h);
    }
}

fn press(h: &mut app::handset::Hand, a: &str) {
    let got = ask(h, a);
    assert!(ok(&got), "{a}: {got:?}");
    quiet(h);
}

#[test]
fn a_new_root_opens_its_ledger_and_its_chain_in_one_press_and_each_step_stands_after_a_kill() {
    let r = root("reroot");
    hurried();
    let v = venue();
    let mut h = hand_with_a_ledger(&r);
    in_venue(&mut h, &v);
    all_sent(&mut h);
    reread(&mut h, &v);
    press(&mut h, &format!(r#"{{"do":"FaceHome","chain":{SEPOLIA}}}"#));
    all_sent(&mut h);
    reread(&mut h, &v);
    press(&mut h, r#"{"do":"FaceName","name":"Lin"}"#);
    all_sent(&mut h);
    reread(&mut h, &v);
    let at = flow(&mut h);
    assert!(said(&at, "shown.reroot.go") == "make" && said(&at, "more.faces.0.a").contains("Lin"), "{at:?}");
    assert_eq!(member(&at, "more.books.0.ok"), &Value::Bool(true), "{at:?}");

    press(&mut h, r#"{"do":"NewIdentity"}"#);
    let (all, picks) = (h.shown_words(), h.shell.new_words.as_ref().expect("new words").picks);
    let answers: Vec<String> = picks.iter().map(|i| format!(r#"[{i},"{}"]"#, all[*i])).collect();
    press(&mut h, &format!(r#"{{"do":"FaceRerootMake","answers":[{}],"label":"new","chain":{SEPOLIA}}}"#, answers.join(",")));
    let mut pressed: Vec<String> = Vec::new();
    for _ in 0..24 {
        let at = flow(&mut h);
        let go = said(&at, "shown.reroot.go").to_string();
        if go == "finish" {
            break;
        }
        assert!(member(&at, "shown.reroot.now").as_int().is_some_and(|n| n > 0), "victim: one who has to begin again after the app was killed: {at:?}");
        let (old, new) = (said(&at, "shown.reroot.old").to_string(), said(&at, "shown.reroot.new").to_string());
        match go.split(':').collect::<Vec<_>>()[..] {
            ["write", "reroot"] => press(&mut h, &format!(r#"{{"do":"FaceReroot","to":"{new}"}}"#)),
            ["write", "origin"] => press(&mut h, &format!(r#"{{"do":"FaceOrigin","from":"{old}"}}"#)),
            ["write", "genesis"] => {
                press(&mut h, r#"{"do":"Genesis","statement":""}"#);
                let kinds: Vec<_> = rows(&mut h).iter().map(|x| x.kind).collect();
                assert_eq!(kinds.len(), 2, "victim: one whose new root stops at an empty ledger: {kinds:?}");
            }
            ["send"] => all_sent(&mut h),
            ["fee"] => {
                assert!(on(member(&at, "reroot.fee"), "can") && !said(&at, "reroot.fee.give").is_empty(), "{at:?}");
                press(&mut h, r#"{"do":"FaceRerootFee","go":true}"#);
            }
            ["switch", id] => {
                press(&mut h, &format!(r#"{{"do":"SwitchIdentity","id":"{id}"}}"#));
                in_venue(&mut h, &v);
            }
            _ => {
                assert!(!said(&at, "reroot.sub").is_empty() || go == "reread", "{at:?}");
                all_sent(&mut h);
                reread(&mut h, &v);
            }
        }
        if pressed.last() != Some(&go) {
            pressed.push(go);
        }
        if pressed.len() < 9 {
            h = again(h, &r);
            reread(&mut h, &v);
        }
    }
    assert_eq!(said(&flow(&mut h), "shown.reroot.go"), "finish", "{pressed:?}");
    let at = flow(&mut h);
    let carried = member(&at, "carries.0.act");
    assert_eq!((said(carried, "do"), said(carried, "name")), ("FaceName", "Lin"), "what the old root was called can be carried over: {at:?}");
    let _ = std::fs::remove_dir_all(&r);
}
