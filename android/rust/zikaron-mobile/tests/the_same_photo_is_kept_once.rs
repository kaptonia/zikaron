mod common;

use common::*;

fn unlocked(r: &std::path::Path) -> app::handset::Hand {
    let mut h = hand(r);
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"Unlock","pin":"{PIN}"}}"#))));
    quiet(&mut h);
    h
}

#[test]
fn the_same_photo_brought_in_twice_and_recorded_once_is_kept_once() {
    let r = root("twice");
    let mut h = hand_with_a_ledger(&r);
    let same = photo(4, 4_000);
    bring(&mut h, "pick", "album", "a.jpg", &same);
    quiet(&mut h);
    write(&mut h, "");
    let kept = sealed(&r);
    bring(&mut h, "pick", "share", "a.jpg", &same);
    quiet(&mut h);
    assert_eq!(sealed(&r).len(), 2);
    assert!(h.close());
    drop(h);
    let _h = unlocked(&r);
    assert_eq!(sealed(&r), kept, "victim: one whose phone fills with copies no record needs");
    let _ = std::fs::remove_dir_all(&r);
}
