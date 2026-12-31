mod common;

use common::*;
use zikaron::json::Value;
use std::sync::Arc;

const SECOND: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";

#[test]
fn the_deleted_identity_is_named_in_the_notice() {
    let r = root("delete");
    let heard = Arc::new(Heard::default());
    let e = start(&r, &heard);
    set_up(&e);
    assert!(e.shown_words().expect("words").is_empty(), "no words leave the library until they are shown");
    assert!(ok(&act(&e, &format!(r#"{{"do":"RevealWords","pin":"{PIN}"}}"#))));
    settle(&e);
    assert_eq!(e.shown_words().expect("words").join(" "), WORDS, "the shown words are the current identity's");
    assert!(matches!(snap(&e, "vault").member("wordsShown"), Some(Value::Bool(true))));
    assert!(ok(&act(&e, r#"{"do":"HideWords"}"#)));
    settle(&e);
    assert!(e.shown_words().expect("words").is_empty(), "hidden again");
    assert!(ok(&act(&e, &format!(r#"{{"do":"ImportIdentity","words":"{SECOND}","seat":"author","label":"second","network":"custom"}}"#))));
    settle(&e);
    let v = snap(&e, "vault");
    let id = match v.member("identities") {
        Some(Value::Arr(rows)) => rows.iter().find(|row| text(row, "label") == "second").map(|row| text(row, "id").to_string()).expect("the second identity is listed"),
        other => panic!("identities: {other:?}"),
    };
    heard.turned.lock().unwrap().clear();
    let got = act(&e, &format!(r#"{{"do":"DeleteIdentity","id":"{id}","pin":"{PIN}"}}"#));
    assert!(ok(&got), "{got:?}");
    settle(&e);
    let said = heard.turned.lock().unwrap().join("\n");
    let want = app::lang::fill1(app::lang::Key::SaidIdentityDeleted, "second");
    assert!(said.contains(&want), "victim: a phone that says an unnamed identity was deleted; heard {said}");
    let _ = std::fs::remove_dir_all(&r);
}
