mod common;

use app::handset::lookout::{self, Note};
use common::*;

const KEY: [u8; 32] = [7; 32];

fn role(h: &mut app::handset::Hand, to: &str, v: &Venue) {
    assert!(ok(&ask(h, &format!(r#"{{"do":"SwitchRole","to":"{to}"}}"#))));
    quiet(h);
    in_venue(h, v);
}

fn after(at: &std::path::Path, now: u64, shown: bool) -> Vec<Note> {
    let list = lookout::read(at, &KEY).expect("the list");
    let (notes, next) = lookout::round(&list, now);
    lookout::write(at, &KEY, &next).expect("kept");
    if shown {
        let ids: Vec<String> = notes.iter().map(|n| n.id.clone()).collect();
        lookout::write(at, &KEY, &lookout::posted(&next, &ids)).expect("kept");
    }
    notes
}

fn bodies(notes: &[Note]) -> Vec<&str> {
    notes.iter().map(|n| n.body.as_str()).collect()
}

#[test]
fn a_round_while_locked_says_each_thing_once_and_leaves_the_apps_own_route_alone() {
    let r = root("round");
    hurried();
    let v = venue();
    let mut h = hand_with_a_ledger(&r);
    in_venue(&mut h, &v);
    let bytes = photo(4, 3_000);
    wrote(&mut h, "dusk.jpg", &bytes);
    all_sent(&mut h);
    let me = {
        let reg = h.shell.identities.as_ref().expect("identities");
        reg.now().expect("one").0.address(app::roles::Role::Grantee).expect("the other side").hex()
    };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("a clock").as_secs();
    let a = ask(
        &mut h,
        &format!(r#"{{"do":"DraftGrant","exclusive":false,"termsFile":"","draft":{{"grantee":"{me}","work":"{}","terms":"{}","history":"","from":"{}","to":"{}","scope":"","upstream":"","supersedes":""}}}}"#, sha(&bytes), sha(b"terms"), now - 5, now + 60 * 86_400),
    );
    assert!(ok(&a), "{a:?}");
    quiet(&mut h);
    all_sent(&mut h);
    look(&mut h, "grants", "{}");
    quiet(&mut h);
    let grant = h.shell.grants.as_ref().and_then(|g| g.first()).expect("a grant").id.clone();
    let code = said(&ask(&mut h, &format!(r#"{{"do":"CopyGrantCode","grant":"{grant}"}}"#)), "answer.code").to_string();
    role(&mut h, "grantee", &v);
    let took = ask(&mut h, &format!(r#"{{"do":"ImportGrant","code":"{code}"}}"#));
    assert!(ok(&took), "{took:?}");
    quiet(&mut h);
    assert!(ok(&ask(&mut h, r#"{"do":"SetProxy","choice":"none"}"#)));
    quiet(&mut h);
    let at = r.join("watch/watch.json");
    h.watch(&at.display().to_string(), Some(&KEY)).expect("on");
    look(&mut h, "held", "{}");
    quiet(&mut h);
    look(&mut h, "home", "{}");
    quiet(&mut h);
    let list = lookout::read(&at, &KEY).expect("reads");
    assert_eq!((list.held.len(), list.route.as_deref()), (1, Some("none")), "{list:?}");

    let route = app::machine::proxy_now();
    assert_eq!(after(&at, now, true), Vec::<Note>::new(), "nothing happened");
    assert_eq!(app::machine::proxy_now(), route, "victim: one whose proxy setting no longer holds once the app is opened again");
    assert_eq!(route, zikaron_net::Choice::Off);

    role(&mut h, "author", &v);
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"Revoke","grant":"{grant}","case":""}}"#))));
    quiet(&mut h);
    all_sent(&mut h);
    lookout::write(&at, &KEY, &list).expect("the grantee's list");
    v.grows(4);
    let first = after(&at, now, false);
    assert_eq!(bodies(&first), ["Held grant revoked"], "victim: one who goes on using a work after the grant was taken back: {first:?}");
    assert_eq!((first[0].title.as_str(), first[0].go.clone()), ("dusk.jpg", format!("held:{grant}")));
    assert_eq!(bodies(&after(&at, now, true)), ["Held grant revoked"], "what the system did not show is said again");
    assert!(after(&at, now, true).is_empty(), "victim: one whose phone rings for the same thing every quarter of an hour");

    assert_eq!(bodies(&after(&at, now + 54 * 86_400, true)), ["My grant ends in 6 days"]);
    assert!(after(&at, now + 55 * 86_400, true).is_empty(), "once in the last week");
    assert_eq!(bodies(&after(&at, now + 60 * 86_400 - 60, true)), ["My grant ends today"]);

    let mut cut = lookout::read(&at, &KEY).expect("reads");
    cut.reach[0].nodes = vec!["http://127.0.0.1:9".into()];
    lookout::write(&at, &KEY, &cut).expect("kept");
    assert!(after(&at, now, true).is_empty(), "victim: one in a lift, told the nodes are down");
    assert_eq!(bodies(&after(&at, now, true)), ["Nodes not responding"]);
    assert!(after(&at, now, true).is_empty());
    let mut back = lookout::read(&at, &KEY).expect("reads");
    back.reach[0].nodes = vec![v.node.url.clone()];
    lookout::write(&at, &KEY, &back).expect("kept");
    assert!(after(&at, now, true).is_empty() && lookout::read(&at, &KEY).expect("reads").silent.is_empty(), "one answer clears the count");

    let mut turn = lookout::read(&at, &KEY).expect("reads");
    let sent = v.sent();
    let tx = |raw: &str| zikaron::hexfmt::encode(&zikaron::cryptox::keccak256(&zikaron::hexfmt::decode(raw).expect("raw")));
    turn.sent = vec![lookout::Sent { id: grant.clone(), title: "dusk.jpg".into(), chain: SEPOLIA, txs: vec![tx(&sent[0])] }];
    lookout::write(&at, &KEY, &turn).expect("kept");
    assert!(after(&at, now, true).is_empty(), "what needs nobody is not said unless all is asked for");
    turn.all = true;
    lookout::write(&at, &KEY, &turn).expect("kept");
    assert_eq!(bodies(&after(&at, now, true)), ["On chain"]);
    let _ = std::fs::remove_dir_all(&r);
}
