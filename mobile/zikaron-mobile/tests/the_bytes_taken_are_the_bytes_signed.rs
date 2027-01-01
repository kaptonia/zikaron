mod common;

use common::*;
use zikaron::json::Value;

#[test]
fn a_photo_is_kept_sealed_signed_by_its_own_bytes_and_given_back_byte_for_byte() {
    let r = root("kept");
    let mut h = hand_with_a_ledger(&r);
    let jpeg = photo(7, 200_000);
    bring(&mut h, "shot", "shot", "IMG_20261228_141207.jpg", &jpeg);
    quiet(&mut h);
    let one = items(&record(&mut h)).remove(0);
    assert_eq!((text(&one, "state"), text(&one, "content")), ("ready", sha(&jpeg).as_str()), "{one:?}");
    assert!(on(&one, "photo"));
    assert_eq!(std::fs::read_dir(r.join("inbox/shot")).expect("the folder").count(), 0, "the photo in the clear is gone once it is kept");
    let kept = sealed(&r);
    assert_eq!(kept.len(), 1);
    let bytes = std::fs::read(&kept[0]).expect("the sealed file");
    assert!(!bytes.windows(12).any(|w| w == &jpeg[60..72]) && bytes[..2] != jpeg[..2], "nothing of the photo reads in the sealed file");
    assert!(!kept[0].display().to_string().contains("IMG"), "nor in its name");
    let before = rows(&mut h).len();
    let said = record(&mut h);
    assert_eq!(text(&said, "name"), "IMG_20261228_141207.jpg", "one file: its name is offered");
    write(&mut h, "");
    let all = rows(&mut h);
    assert_eq!(all.len(), before + 1);
    assert_eq!(all[0].work.as_deref(), Some(sha(&jpeg).as_str()), "victim: one whose record names bytes other than the photo taken");
    let written = record(&mut h).member("written").and_then(Value::as_arr).cloned().expect("written");
    assert_eq!((written.len(), text(&written[0], "id")), (1, all[0].id.as_str()));
    assert_eq!(text(&written[0], "name"), "IMG_20261228_141207.jpg", "no name was signed, and the list shows the file's");
    let back = h.opener(&sha(&jpeg)).expect("there").bytes().expect("opens");
    assert_eq!(back, jpeg, "victim: one who saves the original and holds another file");
    let out = h.room("out").expect("a room");
    let o = h.opener(&sha(&jpeg)).expect("there");
    let at = h.out_place(&out, &o.row.name).expect("a place");
    o.into_file(&at).expect("written out");
    assert_eq!(std::fs::read(&at).expect("read"), jpeg);
    assert!(h.out_place(&r.join("home").display().to_string(), "x").is_err(), "an original goes out by the outbox and nowhere else");

    let twin = bring(&mut h, "pick", "album", "again.jpg", &jpeg);
    quiet(&mut h);
    assert_eq!(sealed(&r).len(), 2, "the same bytes again are kept again");
    h.keep_drop(&[twin]).expect("dropped");
    assert_eq!(sealed(&r), kept, "and what is not recorded goes when it is taken out");

    for files in [String::new(), format!("\"{}\"", r.join("home/x").display()), format!("\"{}\"", kept[0].display())] {
        let a = ask(&mut h, &format!(r#"{{"do":"RecordWork","note":"","files":[{files}]}}"#));
        assert_eq!(text(&a, "said"), "E_APP_PHONE_NOT_TAKEN \u{b7} RecordWork", "victim: a record whose original the app never kept: {files}");
    }
    assert_eq!(rows(&mut h).len(), before + 1);

    let mut bad = bytes.clone();
    let mid = bad.len() / 2;
    bad[mid] ^= 1;
    std::fs::write(&kept[0], &bad).expect("one byte changed");
    let other = std::path::Path::new(&out).join("other.jpg");
    assert!(h.opener(&sha(&jpeg)).expect("there").bytes().is_err());
    assert!(h.opener(&sha(&jpeg)).expect("there").into_file(&other).is_err() && !other.exists(), "victim: one handed half a photo as the original");
    std::fs::write(&kept[0], &bytes).expect("as it was");
    assert!(ok(&ask(&mut h, r#"{"do":"Lock"}"#)));
    quiet(&mut h);
    assert!(h.opener(&sha(&jpeg)).is_err(), "victim: whoever holds the locked phone");
    let _ = std::fs::remove_dir_all(&r);
}
