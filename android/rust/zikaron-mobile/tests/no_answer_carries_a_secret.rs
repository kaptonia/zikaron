mod common;

use common::*;
use zikaron::json::{canon_bytes, parse, Value};

const REST_KEY: &str = "rest-key-0123456789abcdef";
const PASSWORD: &str = "a backup password 9";

#[test]
fn neither_a_page_nor_an_answer_carries_words_a_passcode_a_password_or_a_service_key() {
    let r = root("secrets");
    let mut h = hand_with_a_ledger(&r);
    h.shell
        .commit_settings(|s| {
            s.put_write(31_337, app::key::Address([0x11; 20]), 0, vec!["http://127.0.0.1:9".to_string()]);
            s.rest_on = true;
        })
        .expect("a node that answers nothing");
    h.shell.endpoints = app::chainx::nodes_of(&h.shell.settings);
    let mut said: Vec<Value> = Vec::new();
    for a in [
        format!(r#"{{"do":"AddRest","chain":"31337","base":"https://127.0.0.1:9/api","key":"{REST_KEY}"}}"#),
        format!(r#"{{"do":"RevealWords","pin":"{PIN}"}}"#),
        format!(r#"{{"do":"ExportBackup","pin":"{PIN}","password":"{PASSWORD}","again":"{PASSWORD}","dir":"{}"}}"#, h.room("out").expect("a room")),
        r#"{"do":"SetPin","pin":1}"#.to_string(),
        format!(r#"{{"do":"NoSuch","pin":"{PIN}"}}"#),
        r#"{"do":"NewIdentity"}"#.to_string(),
    ] {
        said.push(ask(&mut h, &a));
        said.extend(quiet(&mut h));
    }
    assert!(h.shell.settings.chain(31_337).is_some_and(|c| !c.rest.is_empty()) && h.shell.machine.rest_keys.of("127.0.0.1:9") == Some(REST_KEY), "the key is held: {said:?}");
    let words = h.shown_words();
    assert_eq!(words.len(), 12, "the words are out, and only this door hands them over");
    let fresh: Vec<String> = h.shell.new_words.as_ref().expect("new words").words().iter().map(|w| w.expose().to_string()).collect();
    for page in app::handset::PAGES {
        for look in ["{}", r#"{"card":"rotate"}"#, r#"{"card":"reroot","checking":true}"#] {
            said.push(h.snapshot(page, &parse(look.as_bytes()).expect("json")).unwrap_or_else(|e| panic!("{page}: {e}")));
            let t = h.turn(now_ms());
            said.push(t.out());
        }
    }
    let all: Vec<String> = said.iter().map(|v| String::from_utf8_lossy(&canon_bytes(v)).into_owned()).collect();
    for x in &all {
        for held in [PIN, PASSWORD, REST_KEY, &words[..3].join(" "), &words[..3].join("\",\""), &fresh[..3].join(" "), &fresh[..3].join("\",\"")] {
            assert!(!x.contains(held), "victim: one whose secret goes to whoever reads the screen's data or a crash report: {held} in {x}");
        }
    }
    assert!(all.iter().any(|x| x.contains("cdef")), "only the end of the service's key is shown");
    let _ = std::fs::remove_dir_all(&r);
}
