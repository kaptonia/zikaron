mod common;

use common::*;
use zikaron::json::Value;

#[test]
fn the_new_record_sheet_offers_a_name_judges_who_it_is_for_and_says_why_it_cannot_write() {
    let r = root("sheet");
    let mut h = hand_with_a_ledger(&r);
    let empty = record(&mut h);
    assert!(!on(&empty, "can") && empty.member("gate").is_none(), "nothing chosen yet, and nothing else in the way");
    let a = bring(&mut h, "pick", "album", "one.png", b"1");
    let b = bring(&mut h, "pick", "file", "two.pdf", b"2");
    quiet(&mut h);
    let v = record(&mut h);
    assert_eq!((text(&v, "name"), on(&v, "can")), ("", true), "two files: no name is offered");
    assert_eq!(items(&v).iter().map(|i| text(i, "kind").to_string()).collect::<Vec<_>>(), ["image", "pdf"]);
    h.keep_drop(&[b]).expect("dropped");
    assert_eq!(text(&record(&mut h), "name"), "one.png", "down to one: its name again");
    let judged = |h: &mut app::handset::Hand, l: &str| look(h, "record", l).member("shown").cloned().expect("shown");
    let wrong = judged(&mut h, r#"{"asked":true,"for":{"app":"","identity":"0x80123b87","ref":"order 7","seat":""}}"#);
    let f = wrong.member("for").expect("for");
    assert!(!text(f, "app").is_empty() && !text(f, "identity").is_empty() && !text(f, "ref").is_empty() && text(f, "seat").is_empty(), "each cell its own reason: {f:?}");
    assert!(!on(&wrong, "can"));
    let good = judged(&mut h, &format!(r#"{{"asked":true,"for":{{"app":"akhuzan","identity":"0x{}","ref":"order-7","seat":"buyer"}}}}"#, "11".repeat(20)));
    assert!(good.member("for").is_some_and(|f| f == &Value::Obj(Vec::new())) && on(&good, "can"));
    assert!(on(&judged(&mut h, r#"{"asked":true}"#), "can"), "all four empty is no one in particular");

    h.keep_drop(&[a]).expect("dropped");
    for i in 0..3u8 {
        bring(&mut h, "pick", "file", &format!("{i}.txt"), &[i; 9]);
    }
    quiet(&mut h);
    let third = text(&items(&record(&mut h))[2], "at").to_string();
    std::fs::remove_file(&third).expect("gone from under it");
    let before = rows(&mut h).len();
    write(&mut h, "");
    let v = record(&mut h);
    let left = items(&v);
    assert_eq!((rows(&mut h).len(), left.len(), text(&left[0], "state")), (before + 2, 1, "bad"), "two are on the ledger, the third stayed on the sheet");
    assert!(text(&v, "stop").contains("2.txt") && !on(&v, "can"), "{v:?}");
    assert_eq!(v.member("written").and_then(Value::as_arr).map(Vec::len), Some(2));

    let ro = text(&items(&v)[0], "id").to_string();
    assert!(ro.is_empty());
    h.shell.handed = Some("0x5555555555555555555555555555555555555555".to_string());
    let v = record(&mut h);
    assert_eq!(v.member("gate").map(|g| text(g, "kind").to_string()), Some("ro".to_string()), "handed over: read only, and said so");
    let _ = std::fs::remove_dir_all(&r);
}
