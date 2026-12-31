mod common;

use common::*;

#[test]
fn the_page_says_which_deletion_it_is_and_the_deletion_done_is_that_one() {
    let r = root("deletion");
    let mut h = hand_with_a_ledger(&r);
    h.shell.commit_settings(|s| s.put_write(31_337, app::key::Address([0x11; 20]), 0, vec!["http://127.0.0.1:9".to_string()])).expect("a chain");
    for i in 0..2u8 {
        bring(&mut h, "pick", "file", &format!("{i}.txt"), &[i; 9]);
        quiet(&mut h);
        write(&mut h, "");
    }
    let id = |h: &mut app::handset::Hand, n: usize| rows(h).iter().filter(|r| r.work.is_some()).nth(n).map(|r| r.id.clone()).expect("a record");
    let told = |h: &mut app::handset::Hand, id: &str| look(h, "works", &format!(r#"{{"open":"{id}"}}"#)).member("one").map(|o| text(o, "del").to_string()).expect("one");
    let (first, second) = (id(&mut h, 0), id(&mut h, 1));
    assert_eq!(told(&mut h, &first), "local", "still waiting to go: deleting it stays here");
    let a = ask(&mut h, &format!(r#"{{"do":"Retract","subject":"{first}","note":""}}"#));
    assert!(ok(&a), "{a:?}");
    quiet(&mut h);
    assert_eq!(told(&mut h, &first), "gone");
    assert!(!h.shell.queue.items.iter().any(|q| q.id == first), "and nothing of it is left to send");
    assert_eq!(h.shell.queue.len(), 2, "the ledger's first entry and the other record");

    app::queue::amend(h.shell.home.as_ref().expect("a home"), |q| q.drop_ids(std::slice::from_ref(&second))).expect("off the queue");
    h.shell.queue.items.retain(|q| q.id != second);
    assert_eq!(told(&mut h, &second), "unchecked", "neither waiting nor looked for on chain yet");
    let a = ask(&mut h, &format!(r#"{{"do":"Retract","subject":"{second}","note":""}}"#));
    assert_eq!(a.member("fault").map(|f| text(f, "code").to_string()), Some(app::fault::Known::NotAudited.as_str().to_string()), "victim: one told a record can be deleted, and refused: {a:?}");
    h.shell.remembered = Some(app::lastread::Anchored { rows: vec![(second.clone(), (31_337, String::new()))], at: 1_700_000_000, whole: true });
    assert_eq!(told(&mut h, &second), "chain", "it is on chain, so its deletion goes there too");
    let a = ask(&mut h, &format!(r#"{{"do":"Retract","subject":"{second}","note":""}}"#));
    assert!(ok(&a), "{a:?}");
    quiet(&mut h);
    assert_eq!(h.shell.queue.len(), 2, "the deletion waits to go on chain");
    let _ = std::fs::remove_dir_all(&r);
}
