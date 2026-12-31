mod common;

use common::*;

#[test]
fn a_file_taken_back_while_it_is_being_sealed_leaves_nothing_in_the_inbox() {
    let r = root("taken-back");
    let mut h = hand_with_a_ledger(&r);
    let room = std::path::PathBuf::from(h.room("pick").expect("a room"));
    let at = room.join("in");
    let size = 300 * 1024 * 1024u64;
    std::fs::File::create(&at).expect("a file").set_len(size).expect("300 MB of zeros");
    let id = h.keep_open("river.mov", "file", false, size).expect("an item");
    h.keep(id, &at.display().to_string()).expect("handed over");
    h.turn(now_ms());
    let one = items(&record(&mut h)).remove(0);
    assert_eq!(text(&one, "state"), "store", "it is still being sealed: {one:?}");
    h.keep_drop(&[id]).expect("taken back");
    assert!(items(&record(&mut h)).is_empty());
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while (room.exists() || !sealed(&r).is_empty()) && std::time::Instant::now() < until {
        h.turn(now_ms());
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(!room.exists(), "victim: one who takes a private film back and leaves it whole and unsealed on the phone");
    assert!(sealed(&r).is_empty(), "nor is its sealed form left");
    let _ = std::fs::remove_dir_all(&r);
}
