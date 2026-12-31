mod common;

use common::*;

#[test]
fn a_large_file_is_kept_and_given_back_without_being_held_whole() {
    let r = root("large");
    let mut h = hand_with_a_ledger(&r);
    let at = std::path::PathBuf::from(h.room("pick").expect("a room")).join("in");
    let size = 300 * 1024 * 1024u64;
    let f = std::fs::File::create(&at).expect("a file");
    f.set_len(size).expect("300 MB of zeros");
    drop(f);
    let id = h.keep_open("river.mov", "file", false, size).expect("an item");
    h.keep(id, &at.display().to_string()).expect("handed over");
    let mut parts = std::collections::BTreeSet::new();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(120);
    loop {
        h.turn(now_ms());
        let one = items(&record(&mut h)).remove(0);
        if text(&one, "state") != "store" || std::time::Instant::now() > until {
            assert_eq!(text(&one, "state"), "ready", "{one:?}");
            break;
        }
        parts.extend(one.member("part").and_then(|p| p.as_int()));
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(parts.len() > 2, "how far it has come is said: {parts:?}");
    let content = text(&items(&record(&mut h))[0], "content").to_string();
    let out = std::path::PathBuf::from(h.room("out").expect("a room")).join("river.mov");
    h.opener(&content).expect("there").into_file(&out).expect("written out");
    assert_eq!(std::fs::metadata(&out).expect("there").len(), size);
    assert_eq!(app::anchorx::file_digest_until(&out, &|| true).map(|d| zikaron::hexfmt::encode(&d)).expect("read"), content);
    let source = include_str!("../../../../crates/app/src/originals.rs");
    assert!(!source.contains("std::fs::read("), "victim: a phone that runs out of memory on a long video");
    let _ = std::fs::remove_dir_all(&r);
}
