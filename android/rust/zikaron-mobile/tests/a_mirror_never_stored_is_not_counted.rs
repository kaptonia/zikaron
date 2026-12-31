mod common;

use common::*;
use zikaron::json::Value;

fn page(h: &mut app::handset::Hand, name: &str, asked: &str) -> Value {
    look(h, name, asked);
    quiet(h);
    look(h, name, asked)
}

#[test]
fn a_mirror_is_another_ledgers_by_its_root_and_one_that_never_reached_the_folder_is_not_counted() {
    let r = root("mirror");
    hurried();
    let mut h = hand_with_a_ledger(&r);
    let (first, second) = (node(), node());
    point(&mut h, &[&first, &second]);
    wrote(&mut h, "dusk.jpg", &photo(4, 2_000));
    assert_eq!(said(&page(&mut h, "settings", "{}"), "more.data.mirror.at"), "");
    let room = h.mirror_room().expect("a room");
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"ExportMirror","to":"{room}"}}"#))));
    let back = quiet(&mut h);
    let made = back.iter().find(|a| text(a, "applied") == "Mirrored").unwrap_or_else(|| panic!("{back:?}"));
    let at = std::path::PathBuf::from(text(made, "path"));
    let manifest = std::fs::read(at.join(zikaron_glue::mirror::MANIFEST)).expect("the mirror's own name");
    let mine = h.shell.seat_root().expect("a ledger").to_ascii_lowercase();
    assert_eq!(zikaron_mobile::own::mirror_root(manifest.clone()), Some(mine.clone()), "a mirror says whose it is");
    let other = String::from_utf8(manifest).expect("text").replace(&mine, &format!("0x{}", "7b".repeat(32)));
    assert_eq!(zikaron_mobile::own::mirror_root(other.into_bytes()), Some(format!("0x{}", "7b".repeat(32))), "victim: one whose other ledger's mirror is written over");
    assert_eq!(zikaron_mobile::own::mirror_root(b"not a mirror".to_vec()), None);

    assert!(ok(&ask(&mut h, r#"{"do":"Measure"}"#)));
    quiet(&mut h);
    assert_ne!(said(&page(&mut h, "settings", "{}"), "more.data.mirror.at"), "", "there is one to count");
    std::fs::remove_dir_all(&at).expect("the host takes back what did not reach the folder");
    assert!(ok(&ask(&mut h, r#"{"do":"Measure"}"#)));
    quiet(&mut h);
    assert_eq!(said(&page(&mut h, "settings", "{}"), "more.data.mirror.at"), "", "victim: one who reads a mirror was made and has none");
    let _ = std::fs::remove_dir_all(&r);
}
