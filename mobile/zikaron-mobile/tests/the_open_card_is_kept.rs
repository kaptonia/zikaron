mod common;

use app::handset::Hand;
use app::task::Kind;
use common::*;
use zikaron::json::parse;

fn page(h: &mut Hand, page: &str, look: &str) {
    h.snapshot(page, &parse(look.as_bytes()).expect("json")).unwrap_or_else(|e| panic!("{page}: {e}"));
}

fn looks(h: &mut Hand) -> u64 {
    quiet(h);
    h.shell.tasks.starts(Kind::Rotate)
}

#[test]
fn the_page_and_card_that_are_open_stay_open_through_what_the_host_reads_every_turn() {
    let r = root("card");
    let mut h = hand_with_a_ledger(&r);
    page(&mut h, "persona", "{}");
    assert_eq!(looks(&mut h), 0, "no card, nothing is looked at");
    page(&mut h, "persona", r#"{"card":"rotate"}"#);
    for each in ["shell", "vault", "wizard", "send"] {
        page(&mut h, each, "{}");
    }
    assert_eq!(looks(&mut h), 1, "victim: one halfway through a key change whose card stops moving because the status line was read");
    page(&mut h, "home", "{}");
    page(&mut h, "persona", r#"{"card":"rotate"}"#);
    assert_eq!(looks(&mut h), 1, "nothing to wait for on the chain: opened again within the same turn, nothing is asked twice");
    page(&mut h, "persona", "{}");
    quiet(&mut h);
    page(&mut h, "persona", r#"{"card":"rotate"}"#);
    assert_eq!(looks(&mut h), 2, "closed and opened: looked at again");
    page(&mut h, "home", "{}");
    quiet(&mut h);
    page(&mut h, "persona", r#"{"card":"rotate"}"#);
    assert!(ok(&ask(&mut h, r#"{"do":"Lock"}"#)));
    page(&mut h, "persona", r#"{"card":"rotate"}"#);
    quiet(&mut h);
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"Unlock","pin":"{PIN}"}}"#))));
    assert_eq!(looks(&mut h), 2, "locked: what was open is forgotten, and nothing asked for while locked is kept");
    assert!(h.snapshot("nowhere", &parse(b"{}").expect("json")).is_err());
    assert!(h.snapshot("persona", &parse(br#"{"card":"no-such"}"#).expect("json")).is_err());
    assert!(h.snapshot("works", &parse(br#"{"q":1}"#).expect("json")).is_err());
    let _ = std::fs::remove_dir_all(&r);
}
