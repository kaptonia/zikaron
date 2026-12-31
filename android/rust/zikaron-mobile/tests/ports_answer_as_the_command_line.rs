mod common;

use common::*;
use std::process::Command;
use zikaron::json::{parse, Value};

fn run(args: &[&str]) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_zikaron-mobile-drive")).args(args).stdin(std::process::Stdio::null()).output().expect("the drive runs");
    parse(&out.stdout).unwrap_or_else(|e| panic!("{args:?}: {e:?}: {} / {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn arr<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.member(key).and_then(Value::as_arr).unwrap_or_else(|| panic!("{key} in {v:?}"))
}

#[cfg(unix)]
fn owners_only(at: &std::path::Path, s: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(at, s).expect("written");
    std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o600)).expect("owner only");
}

#[test]
fn what_the_phone_shows_is_what_the_command_line_answers_from_the_same_data() {
    let r = root("same");
    let (app, script, pass) = (r.join("app"), r.join("script.json"), r.join("pass"));
    owners_only(&pass, PIN);
    let mut h = hand_with_a_ledger(&app);
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"ImportIdentity","words":"{WORDS}","seat":"author","label":"second","network":"custom"}}"#))));
    quiet(&mut h);
    let first = h.shell.identities.as_ref().and_then(|r| r.rows.iter().find(|x| x.label == "t")).map(|x| x.id.clone()).expect("the first identity");
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"SwitchIdentity","id":"{first}"}}"#))));
    quiet(&mut h);
    h.shell.commit_settings(|s| s.put_write(31_337, app::key::Address([0x11; 20]), 5, vec!["http://127.0.0.1:9".to_string()])).expect("a chain");
    let home = h.shell.home.as_ref().expect("a home");
    let kit = home.dir(app::home::Slot::Kits).join("a kit.zkkit");
    std::fs::create_dir_all(home.dir(app::home::Slot::Kits)).expect("the kits' folder");
    std::fs::write(&kit, b"a kit").expect("written");
    app::kitsindex::add(&app::home::machine_dir().expect("the machine"), home, &kit, &format!("0x{}", "ab".repeat(32)), 1_700_000_000, None, Default::default()).expect("listed");
    assert!(h.close(), "nothing is being written");
    drop(h);
    let steps = format!(
        r#"{{"steps":[
        {{"do":"turn"}},
        {{"do":"touch"}},
        {{"do":"act","action":{{"do":"Unlock","pin":"{WRONG}"}}}},
        {{"do":"act","action":{{"do":"Unlock","pin":"{PIN}"}}}},
        {{"do":"act","action":{{"do":"ReadCliPath"}}}},
        {{"do":"act","action":{{"do":"FaceConsent","identity":"0x{0}","role":"publish","pin":""}}}},
        {{"do":"room","kind":"pick"}},
        {{"do":"put","name":"note.txt","bytes":"a file brought in"}},
        {{"do":"act","action":{{"do":"Peek","ask":"size","path":"$room/note.txt"}}}},
        {{"do":"done","path":"$room"}},
        {{"do":"done","path":"$home"}},
        {{"do":"open","url":"file:///sdcard/x"}},
        {{"do":"open","url":"https://a.example/tx/1"}},
        {{"do":"check-pin","pin":"{WRONG}"}},
        {{"do":"snap","page":"vault"}},
        {{"do":"snap","page":"settings"}},
        {{"do":"snap","page":"kit"}},
        {{"do":"snap","page":"held"}},
        {{"do":"quit"}}
    ]}}"#,
        "11".repeat(20)
    );
    std::fs::write(&script, steps.replace('\n', "")).expect("a script");
    let got = run(&["drive", "--home", &app.display().to_string(), "--script", &script.display().to_string(), "--lang", "en"]);
    let steps = arr(&got, "steps");
    let oks: Vec<bool> = steps.iter().map(ok).collect();
    assert_eq!(oks, [true, true, true, true, true, true, true, true, true, true, false, false, true, true, true, true, true, true, true], "{steps:?}");
    let answered = |i: usize| steps[i].member("answer").cloned().expect("an answer");
    assert_eq!(text(&answered(4), "said"), "E_APP_PHONE_NOT_TAKEN \u{b7} ReadCliPath");
    assert_eq!(text(&answered(5), "said"), "E_APP_PHONE_NO_PIN \u{b7} FaceConsent");
    assert_eq!(arr(&got, "opened"), [Value::Str("https://a.example/tx/1".to_string())], "only a web address reaches the host");
    assert_eq!(steps[18].member("answer"), Some(&Value::Bool(true)));
    let whole = String::from_utf8_lossy(&zikaron::json::canon_bytes(&got)).into_owned();
    for held in [PIN, "abandon abandon", WRONG] {
        assert!(!whole.contains(held), "the script's secrets are not said back: {held}");
    }
    let snaps = got.member("snaps").expect("snaps");
    let data = app.join("home/.zikaron-desk.d").display().to_string();
    let desk = |verb: &str| run(&["desk", verb, "--data", &data, "--passcode-file", &pass.display().to_string()]);

    let vault = snaps.member("vault").expect("the vault");
    let bare = run(&["desk", "vault-status", "--data", &data]);
    assert_eq!(bare.member("locked"), Some(&Value::Bool(false)));
    let left = vault.member("triesLeft").and_then(Value::as_int).expect("tries left");
    assert_eq!(bare.member("wrongCount").and_then(Value::as_int), Some(app::keybox::WRONG_LIMIT - left), "{bare:?}");
    assert_eq!(left, app::keybox::WRONG_LIMIT - 1);

    let keys = desk("key-list");
    let mut seats = 0;
    for k in arr(&keys, "keys") {
        let mine = arr(vault, "identities").iter().find(|i| text(i, "id") == text(k, "id")).unwrap_or_else(|| panic!("{k:?} is not on the phone"));
        assert_eq!((text(mine, "label"), text(mine, text(k, "role"))), (text(k, "label"), text(k, "address")), "{k:?}");
        assert_eq!(mine.member("primary"), k.member("primary"));
        if on(k, "current") {
            assert!(on(mine, "current") && text(vault, "role") == text(k, "role"), "{k:?}");
        }
        seats += 1;
    }
    assert_eq!((seats, arr(vault, "identities").len()), (4, 2), "both seats of both identities");
    let listed = |v: &Value, key: &str| v.member(key).and_then(Value::as_arr).map_or(0, |a| a.len());
    assert_eq!((listed(&desk("chain-list"), "chains"), listed(&desk("kit-copies"), "kits")), (1, 1), "there is something to compare");
    assert_eq!(desk("chain-list").member("chains"), snaps.member("settings").and_then(|s| s.member("chains")));
    assert_eq!(desk("kit-copies").member("kits"), snaps.member("kit").and_then(|s| s.member("copies")));
    assert_eq!(desk("held-list").member("held"), snaps.member("held").and_then(|s| s.member("rows")));
    let _ = std::fs::remove_dir_all(&r);
}
