mod common;

use common::*;
use zikaron::json::Value;

const HER: &str = "0x2da333b436f845d65c9a9d7bea9a819062e3c2ff";

fn read(h: &mut app::handset::Hand, code: &str) -> Value {
    let got = h.read_code(code);
    assert_eq!(text(&got, "kind"), "record", "{got:?}");
    quiet(h);
    look(h, "code", "{}").member("shown").cloned().expect("the code's page")
}

fn page(h: &mut app::handset::Hand, name: &str, asked: &str) -> Value {
    look(h, name, asked);
    quiet(h);
    look(h, name, asked)
}

#[test]
fn records_grants_and_packages_go_out_and_come_back_as_what_they_are() {
    let r = root("codes");
    hurried();
    let mut h = hand_with_a_ledger(&r);
    let (first, second) = (node(), node());
    point(&mut h, &[&first, &second]);
    let photo_bytes = photo(3, 4_000);
    let id = wrote(&mut h, "dusk.jpg", &photo_bytes);

    let made = h.code_of(&id);
    let code = said(&made, "code").to_string();
    assert!(code.starts_with("zikaron-record:"), "{made:?}");
    let seen = h.scan(&code, "").expect("scanned");
    assert_eq!((said(&seen, "kind"), said(&seen, "code")), ("record", code.as_str()));
    let shown = read(&mut h, &code);
    assert_eq!(said(&shown, "state.kind"), "none", "{shown:?}");
    assert_eq!((said(&shown, "name"), said(&shown, "id"), said(&shown, "content")), ("dusk.jpg", id.as_str(), sha(&photo_bytes).as_str()));
    assert_eq!(said(&shown, "mine"), id, "it is this phone's own");
    let verify = page(&mut h, "verify", "{}");
    assert_eq!(member(&verify, "more.kit"), &Value::Null, "a code's result is not shown on the packages' page");

    first.closes(true);
    second.closes(true);
    assert!(h.check_code());
    quiet(&mut h);
    let shown = look(&mut h, "code", "{}").member("shown").cloned().expect("shown");
    assert_eq!(said(&shown, "state.kind"), "unread", "victim: one told a record is not on chain while no node answered: {shown:?}");
    first.closes(false);
    second.closes(false);
    assert!(h.check_code());
    quiet(&mut h);

    let pick = |h: &app::handset::Hand, name: &str, bytes: &[u8]| {
        let at = std::path::Path::new(&h.room("pick").expect("a room")).join(name);
        std::fs::write(&at, bytes).expect("written");
        at.display().to_string()
    };
    let same = pick(&h, "from a friend.jpg", &photo_bytes);
    let other = pick(&h, "squeezed.jpg", &photo(3, 200));
    let folder = std::path::Path::new(&h.room("pick").expect("a room")).join("gone").display().to_string();
    for (path, kind) in [(&same, "ok"), (&other, "no"), (&folder, "unread")] {
        h.compare(path).expect("compared");
        let at_once = look(&mut h, "code", "{}");
        assert!(["reading", kind].contains(&said(&at_once, "shown.cmp.kind")), "{at_once:?}");
        quiet(&mut h);
        let shown = look(&mut h, "code", "{}");
        assert_eq!(said(&shown, "shown.cmp.kind"), kind, "victim: one who picked the original and was told nothing: {shown:?}");
        assert_eq!(said(&shown, "shown.state.kind"), "none", "a file that matches puts nothing on chain");
    }
    assert!(h.compare(&r.join("home/ledger").display().to_string()).is_err());

    let room = std::path::Path::new(&same).parent().expect("its room").to_path_buf();
    h.compare(&same).expect("compared");
    quiet(&mut h);
    assert_eq!(h.leave_result("code"), Ok(true));
    assert_eq!(member(&look(&mut h, "code", "{}"), "shown"), &Value::Null, "victim: whoever is handed the phone and sees what was checked before");
    assert!(!room.exists() && h.shell.verified.is_none(), "and what was handed in to be compared is gone");
    assert!(h.leave_result("nothing").is_err());

    let work = sha(&photo_bytes);
    let terms = b"the terms, word for word";
    let hash = sha(terms);
    let window = (NOW - 86_400 * 24, NOW + 86_400 * 6 + 17);
    let grant = granted(&mut h, &Granting { grantee: HER, work: &work, terms: &hash, window: Some(window) });
    let doc = pick(&h, "terms 2026.pdf", terms);
    let home = h.shell.home.as_ref().expect("a home");
    app::termsx::keep(home, &grant, &hash, true, Some(std::path::Path::new(&doc))).expect("kept");
    h.shell.stale_grants();
    assert!(ok(&ask(&mut h, r#"{"do":"ReadChainTime"}"#)));
    quiet(&mut h);
    let listed = page(&mut h, "grants", &format!(r#"{{"open":"{grant}"}}"#));
    assert_eq!(said(&listed, "more.kind"), "some");
    assert_eq!(said(&listed, "more.one.left"), "Expires in 7 days", "{listed:?}");
    assert_eq!((said(&listed, "more.one.workEntry"), said(&listed, "more.one.doc")), (id.as_str(), "terms 2026.pdf"));
    assert!(on(member(&listed, "more.one"), "renews") && on(member(&listed, "more.one.original"), "ok"));

    let cells = format!(r#""grantee":"{HER}","work":"{work}","terms":"{hash}""#);
    let form = |more: &str| format!(r#"{{"form":{{{cells},{more}}}}}"#);
    let thirty = page(&mut h, "grants", &form(r#""days":30"#));
    assert_eq!(member(&thirty, "more.clashes"), &Value::Int(1), "victim: one shown no overlap where there is one: {thirty:?}");
    assert_eq!(said(&thirty, "more.clash.0.id"), grant);
    let over = page(&mut h, "grants", &form(r#""day":"2026-10-01","at":["25",""],"lasts":["30","",""]"#));
    assert!(!on(member(&over, "shown.form"), "ready") && on(member(&over, "more.span"), "bad"), "{over:?}");
    let none = page(&mut h, "grants", &form(r#""none":true"#));
    assert!(on(member(&none, "shown.form"), "ready") && said(&none, "more.span.from").is_empty());

    let again = h.renew(&grant).expect("a renewal");
    assert_eq!((said(&again, "grantee"), said(&again, "work"), said(&again, "terms")), (HER, work.as_str(), hash.as_str()));
    assert!(on(&again, "exclusive") && on(&again, "after"));
    let kept = std::fs::read(said(&again, "file.path")).expect("the terms are laid out again");
    assert_eq!((kept.as_slice(), said(&again, "file.name")), (&terms[..], "terms 2026.pdf"), "victim: one who renews and sends a grant whose terms are not in the package");
    let list = |key: &str| member(&again, key).as_arr().expect("cells").iter().map(|x| format!("\"{}\"", x.as_str().unwrap_or_default())).collect::<Vec<_>>().join(",");
    let renewed = page(&mut h, "grants", &form(&format!(r#""day":"{}","at":[{}],"lasts":[{}]"#, said(&again, "day"), list("at"), list("lasts"))));
    let from: u64 = said(&renewed, "more.span.from").parse().expect("a start");
    assert!(from > window.1 && from - window.1 <= 60, "it takes up where the old one ends: {from} {window:?}");
    assert_eq!(member(&renewed, "more.clashes"), &Value::Int(0), "victim: one whose renewal is refused by the grant it renews: {renewed:?}");

    let code = ask(&mut h, &format!(r#"{{"do":"CopyGrantCode","grant":"{grant}"}}"#));
    let code = said(&code, "answer.code").to_string();
    let seen = h.scan(&format!("  {code}\n"), "").expect("scanned");
    assert_eq!((said(&seen, "kind"), said(&seen, "code")), ("grant", code.as_str()));
    let went = ask(&mut h, &format!(r#"{{"do":"CheckPayload","code":"{code}","endpoints":"","registry":"","fromBlock":"","now":"","file":"","terms":""}}"#));
    assert!(ok(&went), "{went:?}");
    quiet(&mut h);
    let checked = page(&mut h, "verify", "{}");
    assert_eq!(said(&checked, "more.grant.issuer"), h.shell.anchor.expect("a key").hex(), "{checked:?}");
    assert_eq!(member(&checked, "more.grant.hops").as_arr().map(Vec::len), Some(1));
    let terms_again = pick(&h, "terms.pdf", terms);
    h.compare_side(&terms_again, true).expect("compared");
    quiet(&mut h);
    let checked = look(&mut h, "verify", "{}");
    assert_eq!((said(&checked, "more.grant.terms.kind"), said(&checked, "more.grant.file.kind")), ("ok", "none"));
    let file = pick(&h, "sent to me.jpg", &photo_bytes);
    h.compare_side(&file, false).expect("compared");
    quiet(&mut h);
    assert_eq!(h.leave_result("grant"), Ok(true));
    assert_eq!(member(&look(&mut h, "verify", "{}"), "more.grant"), &Value::Null);

    assert!(ok(&ask(&mut h, r#"{"do":"SwitchRole","to":"grantee"}"#)));
    quiet(&mut h);
    let lately = member(&look(&mut h, "home", "{}"), "lately").clone();
    let first = member(&lately, "rows.0").clone();
    assert_eq!((said(&first, "kind"), said(&first, "go")), ("check", "grant"), "victim: one who checked a grant and is told nothing was done: {lately:?}");
    assert!(said(&first, "said").starts_with("Verified grant: ") && said(&lately, "file.said") == "Match", "{lately:?}");
    ask(&mut h, r#"{"do":"Lock"}"#);
    quiet(&mut h);
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"Unlock","pin":"{PIN}"}}"#))));
    quiet(&mut h);
    let lately = member(&look(&mut h, "home", "{}"), "lately").clone();
    assert!(member(&lately, "file") == &Value::Null && !format!("{lately:?}").contains("Verified grant"), "victim: whoever unlocks the phone next and reads what was checked before: {lately:?}");

    let _ = std::fs::remove_dir_all(&r);
}
