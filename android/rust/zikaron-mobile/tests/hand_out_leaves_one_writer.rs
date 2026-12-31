mod common;

use app::handset::turnover::Stored;
use common::*;
use std::path::Path;
use zikaron_seal::handover::{self, HandId, Note, Pen};

fn writes(h: &mut app::handset::Hand) -> bool {
    let a = ask(h, r#"{"do":"Annotate","subject":"","note":"a line"}"#);
    let went = ok(&a);
    quiet(h);
    went
}

fn take(h: &mut app::handset::Hand, file: &Path) -> zikaron::json::Value {
    let at = Path::new(&h.room("pick").expect("a room")).join("back.zkhand");
    std::fs::copy(file, &at).expect("handed in");
    h.hand_take(&at.display().to_string()).expect("reading");
    let all = quiet(h);
    all.into_iter().find(|x| said(x, "kind") == "hand").expect("an answer")
}

#[test]
fn a_ledger_handed_over_is_written_nowhere_here_until_the_file_handed_back_is_taken_in() {
    let r = root("handover");
    let mut h = hand_with_a_ledger(&r.join("app"));
    assert!(writes(&mut h));

    let id = h.shell.queue.items[0].id.clone();
    let was = h.shell.queue.items[0].step.clone();
    h.shell.queue.mark(&[id], app::queue::Step::Submitted { tx: format!("0x{}", "0a".repeat(32)), chain: CHAIN, nonce: Some(7) });
    let f = h.hand_out().expect_err("victim: a batch on its way lands on a ledger another device is already writing");
    assert!(!f.human().is_empty() && h.shell.handed_off.is_none());
    h.shell.queue.items[0].step = was;

    let first = h.hand_out().expect("handed out");
    assert!(first.contains("/ledger-") && first.ends_with(".zkhand"), "{first}");
    assert!(!writes(&mut h), "victim: two devices writing one ledger, which breaks its chain for good");
    h.hand_stored(Stored::Untouched).expect("nothing left the phone");
    assert!(!Path::new(&first).exists() && writes(&mut h), "the file was never stored: everything is as it was");

    let again = h.hand_out().expect("handed out");
    let kept = r.join("first.zkhand");
    std::fs::copy(&again, &kept).expect("stored");
    h.hand_stored(Stored::Unsure).expect("said");
    assert!(!writes(&mut h), "a file that may be out there counts as out there");
    let refused = ask(&mut h, r#"{"do":"Annotate","subject":"","note":"a line"}"#);
    assert!(!said(&refused, "fault.next").to_lowercase().contains("command line"), "a phone has none: {refused:?}");
    let data = page_data(&mut h);
    assert!(on(&data, "away") && on(&data, "can"));
    let same = h.hand_out().expect("the same file again");
    let (a, b) = (zikaron_cli::handoff::read_file(&kept), zikaron_cli::handoff::read_file(Path::new(&same)));
    let id = |x: Result<(Vec<Vec<u8>>, _), _>| x.map(|(items, note): (Vec<Vec<u8>>, Note)| (items.len(), note.id.hex())).unwrap_or_else(|_| panic!("reads"));
    assert_eq!(id(a), id(b), "one number for one handover");
    h.hand_stored(Stored::Whole).expect("stored");
    assert!(!writes(&mut h));

    let bad = take(&mut h, &kept);
    assert!(!ok(&bad) && !said(&bad, "fault.human").is_empty(), "the file this phone gave out is not the one coming back: {bad:?}");
    let junk = r.join("junk.pdf");
    std::fs::write(&junk, b"%PDF").expect("written");
    assert!(!ok(&take(&mut h, &junk)) && !writes(&mut h));

    let before = h.shell.home.as_ref().expect("a home").ledger().expect("a ledger").pile().expect("entries").items.len();
    let back = r.join("back.zkhand");
    let (theirs, note) = zikaron_cli::handoff::read_file(&kept).unwrap_or_else(|u| panic!("{}", u.token));
    there(&h, theirs, &note, &back);
    let took = take(&mut h, &back);
    assert!(ok(&took), "{took:?}");
    assert_eq!(member(&took, "written"), &zikaron::json::Value::Int(1));
    quiet(&mut h);
    let items = h.shell.home.as_ref().expect("a home").ledger().expect("a ledger").pile().expect("entries").items;
    assert_eq!(items.len(), before + 1, "what was written there is here");
    assert!(!on(&page_data(&mut h), "away"));
    let _ = std::fs::remove_dir_all(&r);
}

fn page_data(h: &mut app::handset::Hand) -> zikaron::json::Value {
    app::handset::turnover::out(&h.shell)
}

fn there(h: &app::handset::Hand, theirs: Vec<Vec<u8>>, note: &Note, to: &Path) {
    let (new, pen) = handover::take(&zikaron_cli::handoff::Zk, &Pen::Holds { took: None }, &[], note, &theirs).unwrap_or_else(|_| panic!("the other device takes it in"));
    assert_eq!(new.len(), theirs.len());
    let at = zikaron_cli::ledger::root_of(&theirs).expect("its root");
    let (seq, prev) = zikaron_cli::ledger::tip(&at, &theirs).expect("its tip");
    let body = zikaron::json::Value::Obj(vec![("note_md".into(), zikaron::json::Value::Str("written on the other device".into()))]);
    let e = app::entryx::seal(&secret(h), "annotation", seq, Some(&prev), body).expect("sealed");
    let all: Vec<Vec<u8>> = theirs.into_iter().chain([e.bytes]).collect();
    let (back, _) = handover::give(&pen, HandId([7; 16]));
    zikaron_cli::handoff::write_file(to, &all, &back).unwrap_or_else(|t| panic!("{}", t.code()));
}
