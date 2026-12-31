mod common;

use app::handset::lookout;
use common::*;

const HER: &str = "0x2da333b436f845d65c9a9d7bea9a819062e3c2ff";
const KEY: [u8; 32] = [7; 32];
const REST_KEY: &str = "rest-key-0123456789abcdef";

fn turned(h: &mut app::handset::Hand) -> Vec<zikaron::json::Value> {
    let mut all = Vec::new();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        let t = h.turn(now_ms());
        all.extend(t.notify);
        if t.wake_ms.is_none_or(|w| w > 100) || std::time::Instant::now() > until {
            return all;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

fn files(dir: &std::path::Path) -> usize {
    std::fs::read_dir(dir).map(|d| d.flatten().count()).unwrap_or(0)
}

#[test]
fn nothing_is_listed_or_said_until_the_watch_is_on_and_nothing_stays_once_it_is_off() {
    let r = root("watch");
    hurried();
    let mut h = hand_with_a_ledger(&r);
    let n = node();
    point(&mut h, &[&n]);
    h.shell.commit_settings(|s| s.rest_on = true).expect("on");
    ask(&mut h, &format!(r#"{{"do":"AddRest","chain":"{CHAIN}","base":"https://127.0.0.1:9/api","key":"{REST_KEY}"}}"#));
    let bytes = photo(3, 4_000);
    wrote(&mut h, "a secret garden at dawn.jpg", &bytes);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("a clock").as_secs();
    let dir = r.join("watch");
    let at = dir.join("watch.json");
    let path = at.display().to_string();
    let grant = granted(&mut h, &Granting { grantee: HER, work: &sha(&bytes), terms: &sha(b"terms"), window: Some((now - 5, now + 3 * 86_400 + 900)) });
    assert!(turned(&mut h).is_empty() && files(&dir) == 0, "victim: one who never asked for it and whose lock screen names a grant");

    assert!(h.watch(&path, Some(&KEY[..5])).is_err());
    h.watch(&path, Some(&KEY)).expect("on");
    look(&mut h, "home", "{}");
    let said_now: Vec<String> = [turned(&mut h), { look(&mut h, "works", "{}"); turned(&mut h) }].concat().iter().map(|x| format!("{}|{}|{}", said(x, "title"), said(x, "body"), said(x, "go"))).collect();
    assert_eq!(said_now.len(), 1, "{said_now:?}");
    assert!(said_now[0].contains("The grant ends in 4 days") && said_now[0].ends_with(&format!("grant:{grant}")), "{said_now:?}");
    look(&mut h, "grants", "{}");
    assert!(turned(&mut h).is_empty(), "said once");
    let raw = std::fs::read(&at).expect("the list");
    let has = |b: &[u8], x: &str| b.windows(x.len()).any(|w| w == x.as_bytes());
    assert!(!has(&raw, "garden") && !has(&raw, &grant[2..20]) && !has(&raw, "127.0.0.1"), "victim: one whose works can be read off a list the app left outside its keybox");
    assert!(lookout::read(&at, &[8; 32]).is_err(), "it opens under its own key alone");
    let list = lookout::read(&at, &KEY).expect("reads");
    let plain = format!("{list:?}");
    let words = {
        ask(&mut h, &format!(r#"{{"do":"RevealWords","pin":"{PIN}"}}"#));
        quiet(&mut h);
        h.shown_words()
    };
    assert_eq!(words.len(), 12);
    for held in [PIN, REST_KEY, words[..3].join(" ").as_str(), "terms", "a ledger on a phone"] {
        assert!(!plain.contains(held), "victim: one whose secrets sit in a list a background job can open: {held}");
    }
    assert!(list.grants.iter().all(|x| x.title.chars().count() <= 24) && list.grants.len() == 1);

    assert!(ok(&ask(&mut h, r#"{"do":"HideWords"}"#)));
    assert!(ok(&ask(&mut h, r#"{"do":"SwitchRole","to":"grantee"}"#)));
    turned(&mut h);
    let list = lookout::read(&at, &KEY).expect("reads");
    assert!(list.grants.is_empty() && list.who.ends_with(":grantee"), "victim: whoever uses the phone next and is told of another's grants: {list:?}");
    assert!(ok(&ask(&mut h, r#"{"do":"SwitchRole","to":"author"}"#)));
    turned(&mut h);

    app::keybox::lock();
    h.shell.reread_vault();
    turned(&mut h);
    assert!(at.exists(), "it stands while the app is locked");
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"Unlock","pin":"{PIN}"}}"#))));
    turned(&mut h);

    h.watch(&path, None).expect("off");
    assert_eq!(files(&dir), 0, "victim: one who turned it off and left the list behind");
    wrote(&mut h, "rain.jpg", &photo(9, 100));
    assert!(turned(&mut h).is_empty() && files(&dir) == 0);
    let _ = std::fs::remove_dir_all(&r);
}
