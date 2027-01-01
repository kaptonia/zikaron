mod common;

use app::handset::Hand;
use common::*;

const HER: &str = "0x2da333b436f845d65c9a9d7bea9a819062e3c2ff";

fn page(h: &mut Hand, name: &str, asked: &str) -> zikaron::json::Value {
    look(h, name, asked);
    quiet(h);
    look(h, name, asked)
}

#[test]
fn a_record_whose_recorder_gave_it_no_name_is_called_the_same_on_every_page() {
    let r = root("unnamed");
    hurried();
    let mut h = hand_with_a_ledger(&r);
    let n = node();
    point(&mut h, &[&n]);
    let bytes = photo(3, 4_000);
    bring(&mut h, "pick", "file", "dusk.jpg", &bytes);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while text(&items(&record(&mut h))[0], "state") == "store" && std::time::Instant::now() < until {
        h.turn(now_ms());
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    write(&mut h, "");
    let work = sha(&bytes);
    let id = rows(&mut h).into_iter().find(|x| x.work.as_deref() == Some(work.as_str())).expect("the record").id;
    let grant = granted(&mut h, &Granting { grantee: HER, work: &work, terms: &sha(b"terms"), window: Some((NOW - 5, NOW + 86_400)) });
    let record_code = said(&h.code_of(&id), "code").to_string();
    let grant_code = said(&ask(&mut h, &format!(r#"{{"do":"CopyGrantCode","grant":"{grant}"}}"#)), "answer.code").to_string();
    let name = &work[..10];

    assert_eq!(text(&h.read_code(&record_code), "kind"), "record");
    quiet(&mut h);
    let went = ask(&mut h, &format!(r#"{{"do":"CheckPayload","code":"{grant_code}","ledgers":[],"endpoints":"","registry":"","fromBlock":"","now":"","file":"","terms":""}}"#));
    assert!(ok(&went), "{went:?}");
    quiet(&mut h);
    h.shell.rows = None;
    let code = look(&mut h, "code", "{}");
    assert_eq!(said(&code, "shown.name"), name, "victim: one who scans a record and cannot find it in the list of grants under that name");
    let checked = look(&mut h, "verify", "{}");
    assert_eq!(said(&checked, "more.grant.head.sub"), name, "{checked:?}");

    assert!(ok(&ask(&mut h, r#"{"do":"SwitchRole","to":"grantee"}"#)));
    quiet(&mut h);
    let took = ask(&mut h, &format!(r#"{{"do":"ImportGrant","code":"{grant_code}"}}"#));
    assert!(ok(&took), "{took:?}");
    quiet(&mut h);
    let held = page(&mut h, "held", &format!(r#"{{"open":"{grant}"}}"#));
    assert_eq!((said(&held, "more.one.name"), said(&held, "shown.detail.name")), (name, name), "{held:?}");
    let _ = std::fs::remove_dir_all(&r);
}
