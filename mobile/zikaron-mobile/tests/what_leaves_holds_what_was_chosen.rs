mod common;

use common::*;
use std::collections::BTreeSet;
use zikaron::json::Value;

fn page(h: &mut app::handset::Hand, name: &str, asked: &str) -> Value {
    look(h, name, asked);
    quiet(h);
    look(h, name, asked)
}

fn on_disk(h: &app::handset::Hand) -> BTreeSet<Vec<u8>> {
    let home = h.shell.home.as_ref().expect("a home").root().join(zikaron_seal::envelope::LEDGER_DIR);
    app::local::Ledger::open(&home).and_then(|l| l.pile()).expect("the ledger").items.into_iter().collect()
}

fn in_a_package_of(h: &mut app::handset::Hand, ids: &[&str]) -> BTreeSet<Vec<u8>> {
    let ids = ids.join(" ");
    let kit = page(h, "kit", &format!(r#"{{"ids":"{ids}"}}"#));
    let out = said(&kit, "more.out");
    let a = ask(h, &format!(r#"{{"do":"ExportKit","from":"","to":"","ids":"{ids}","attach":"","note":"","out":"{out}","form":"file","originals":"listed","companion":false,"since":"","until":"","leaveOut":[],"recipient":"","recipientKey":""}}"#));
    assert!(ok(&a), "{a:?}");
    let landed = quiet(h);
    assert!(landed.iter().any(|x| said(x, "kind") == "kit" && on(x, "ok")), "{landed:?}");
    let kit = page(h, "kit", r#"{"copies":true}"#);
    let bytes = std::fs::read(said(&kit, "more.made.path")).expect("the package");
    let pairs = zikaron_glue::container::decode(&bytes).expect("a package");
    pairs.into_iter().filter(|(_, b)| zikaron_glue::book::check(b).is_ok()).map(|(_, b)| b).collect()
}

fn ids_of(items: &BTreeSet<Vec<u8>>) -> BTreeSet<String> {
    items.iter().map(|b| zikaron::hexfmt::encode(&zikaron_glue::book::entry_id(b))).collect()
}

#[test]
fn a_code_and_a_package_carry_the_records_chosen_and_what_they_stand_on() {
    let r = root("chosen");
    hurried();
    let mut h = hand_with_a_ledger(&r);
    let (first, second) = (node(), node());
    point(&mut h, &[&first, &second]);
    let [a, b, c] = [1u8, 2, 3].map(|n| wrote(&mut h, &format!("{n}.jpg"), &photo(n, 2_000)));
    let all = on_disk(&h);

    let code = said(&h.code_of(&b), "code").to_string();
    let read = zikaron_glue::recordcode::decode(&code).expect("a code");
    let carried: BTreeSet<Vec<u8>> = read.items.into_iter().collect();
    assert_eq!(read.id, b);
    assert!(carried.is_subset(&all), "victim: one shown a record that is not the one signed: every entry in the code is the ledger's, byte for byte");
    let alone = in_a_package_of(&mut h, &[&b]);
    assert_eq!(ids_of(&carried), ids_of(&alone), "a code holds what a package of that record alone holds");
    assert_eq!(carried, alone);
    assert!(!ids_of(&alone).contains(&a) && !ids_of(&alone).contains(&c), "victim: one who chose a record and sent the ones left out: {:?}", ids_of(&alone));

    let two = in_a_package_of(&mut h, &[&a, &c]);
    let (had, base) = (ids_of(&two), ids_of(&alone));
    assert!(two.is_subset(&all) && had.contains(&a) && had.contains(&c) && !had.contains(&b), "{had:?}");
    assert_eq!(had.iter().filter(|x| **x != a && **x != c).collect::<BTreeSet<_>>(), base.iter().filter(|x| **x != b).collect::<BTreeSet<_>>(), "and beside them only what any record stands on");
    let _ = std::fs::remove_dir_all(&r);
}
