mod common;

use common::*;

fn unlocked(r: &std::path::Path) -> app::handset::Hand {
    let mut h = hand(r);
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"Unlock","pin":"{PIN}"}}"#))));
    quiet(&mut h);
    h
}

#[test]
fn what_no_ledger_holds_goes_what_one_holds_stays_and_an_unread_ledger_deletes_nothing() {
    let r = root("drafts");
    let mut h = hand_with_a_ledger(&r);
    let (signed, loose) = (photo(1, 4_000), photo(2, 4_000));
    bring(&mut h, "shot", "shot", "signed.jpg", &signed);
    quiet(&mut h);
    write(&mut h, "");
    let held = sealed(&r);
    let mut table = app::originals::all().expect("the index");
    table[0].signed = false;
    app::originals::add(table.remove(0)).expect("as if the app had been killed before marking it");
    bring(&mut h, "shot", "shot", "loose.jpg", &loose);
    quiet(&mut h);
    assert_eq!(sealed(&r).len(), 2);
    assert!(ok(&ask(&mut h, r#"{"do":"Lock"}"#)));
    quiet(&mut h);
    assert_eq!(items(&record(&mut h)).len(), 1);
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"Unlock","pin":"{PIN}"}}"#))));
    quiet(&mut h);
    assert_eq!((items(&record(&mut h)).len(), sealed(&r).len()), (1, 2), "victim: one whose photos waiting to be recorded went when the phone locked itself");
    assert!(h.close());
    drop(h);

    let ledger = walk(&r.join("home")).into_iter().find(|p| p.parent().is_some_and(|d| d.ends_with("ledger"))).expect("an entry on disk");
    let whole = std::fs::read(&ledger).expect("read");
    std::fs::write(&ledger, b"not an entry").expect("spoiled");
    let mut h = unlocked(&r);
    assert_eq!(sealed(&r).len(), 2, "victim: one whose ledger did not read once, and whose originals went with it");
    assert!(h.close());
    drop(h);
    std::fs::write(&ledger, &whole).expect("as it was");

    std::fs::write(r.join("originals/.tmp-0011223344556677"), b"half").expect("a file being written when the app was killed");
    let h = unlocked(&r);
    assert_eq!(sealed(&r).iter().filter(|p| !p.display().to_string().contains(".tmp")).cloned().collect::<Vec<_>>(), held, "only what a ledger holds is left");
    let table = app::originals::all().expect("the index");
    assert_eq!((table.len(), table[0].signed), (1, true), "and it is marked again");
    assert_eq!(h.opener(&sha(&signed)).expect("there").bytes().expect("opens"), signed);
    let _ = std::fs::remove_dir_all(&r);
}

fn walk(at: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(at).expect("a folder").flatten() {
        let p = e.path();
        if p.is_dir() { out.extend(walk(&p)) } else { out.push(p) }
    }
    out
}
