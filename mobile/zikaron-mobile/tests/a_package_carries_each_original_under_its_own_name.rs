mod common;

use common::*;
use zikaron::json::Value;

const HER: &str = "0x2da333b436f845d65c9a9d7bea9a819062e3c2ff";
const KEY: &str = "0x0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";

fn page(h: &mut app::handset::Hand, name: &str, asked: &str) -> Value {
    look(h, name, asked);
    quiet(h);
    look(h, name, asked);
    quiet(h);
    look(h, name, asked)
}

fn export(h: &mut app::handset::Hand, kit: &Value, ids: &str, attach: &[String], more: &str) -> Vec<Value> {
    let out = said(kit, "more.out");
    let a = ask(
        h,
        &format!(
            r#"{{"do":"ExportKit","from":"","to":"","ids":"{ids}","attach":"{}","note":"","out":"{out}","form":"file","originals":"listed","companion":false,"since":"","until":"","leaveOut":[],{more}}}"#,
            attach.join("\\n")
        ),
    );
    assert!(ok(&a), "{a:?}");
    quiet(h)
}

#[test]
fn a_package_and_a_grant_file_leave_whole_and_come_in_told_for_what_they_are() {
    let r = root("packages");
    hurried();
    let mut h = hand_with_a_ledger(&r);
    let n = node();
    point(&mut h, &[&n]);
    let (one, two) = (photo(1, 3_000), photo(2, 3_000));
    let a = wrote(&mut h, "dusk.jpg", &one);
    let b = wrote(&mut h, "dusk.jpg", &two);
    let c = wrote(&mut h, "rain.jpg", &photo(9, 3_000));
    let ids = format!("{a} {b} {c}");
    let gone = h.opener(&sha(&photo(9, 3_000))).expect("there");
    std::fs::remove_file(r.join("originals").join(&gone.row.at)).expect("one original is lost");

    let kit = page(&mut h, "kit", &format!(r#"{{"ids":"{ids}"}}"#));
    let originals = member(&kit, "more.originals").as_arr().cloned().expect("originals");
    assert_eq!(originals.iter().map(|o| on(o, "here")).filter(|x| *x).count(), 2, "{originals:?}");
    assert!(originals.iter().any(|o| said(o, "original.name") == "rain.jpg" && !said(o, "why").is_empty()), "victim: one who sends a package short of a photo and is not told");
    let mut outs = Vec::new();
    for bytes in [&one, &two] {
        let room = h.room("out").expect("a room");
        let o = h.opener(&sha(bytes)).expect("there");
        let at = h.out_place(&room, &o.row.name).expect("a place");
        o.into_file(&at).expect("written out");
        outs.push(at.display().to_string());
    }
    let stray = std::path::Path::new(&h.room("pick").expect("a room")).join("stray.txt").display().to_string();
    std::fs::write(&stray, b"not one of them").expect("written");
    outs.push(stray);
    let landed = export(&mut h, &kit, &ids, &outs, r#""recipient":"","recipientKey":"""#);
    assert!(landed.iter().any(|x| said(x, "kind") == "kit" && on(x, "ok")), "{landed:?}");
    let kit = page(&mut h, "kit", r#"{"copies":true}"#);
    let left = member(&kit, "more.made.left").as_arr().cloned().expect("what stayed out");
    assert_eq!(left.iter().map(|x| said(x, "name")).collect::<Vec<_>>(), ["stray.txt", "#3 rain.jpg"], "victim: one whose package lacks a photo and says nothing of it: {kit:?}");
    let path = said(&kit, "more.made.path").to_string();
    let pairs = zikaron_glue::container::decode(&std::fs::read(&path).expect("the package")).expect("a package");
    let held = zikaron_glue::extract::originals_in_pairs(&pairs);
    let names: Vec<(&str, bool)> = held.iter().map(|(o, bytes)| (o.name.as_str(), bytes.as_ref().is_some_and(|x| *x == one || *x == two))).collect();
    assert_eq!(names.iter().filter(|(n, whole)| n.starts_with("dusk") && *whole).count(), 2, "victim: one whose photos arrive named by a string of random letters: {names:?}");
    let copy = member(&kit, "more.copies.0");
    assert_eq!((said(copy, "path"), said(copy, "state"), member(copy, "entries")), (path.as_str(), "here", &Value::Int(4)), "{copy:?}");
    std::fs::remove_file(&path).expect("taken away");
    assert_eq!(said(&page(&mut h, "kit", "{}"), "more.copies.0.state"), "gone");

    let kit = page(&mut h, "kit", &format!(r#"{{"ids":"{a}","addressed":true,"recipientKey":"{KEY}"}}"#));
    let landed = export(&mut h, &kit, &a, &[outs[0].clone()], &format!(r#""recipient":"","recipientKey":"{KEY}""#));
    assert!(landed.iter().any(|x| said(x, "kind") == "kit" && on(x, "ok")), "{landed:?}");
    let kit = page(&mut h, "kit", "{}");
    let sealed = said(&kit, "more.made.path").to_string();
    let bytes = std::fs::read(&sealed).expect("the package");
    let plain = photo(1, 3_000);
    assert!(!bytes.windows(16).any(|w| w == &plain[100..116]) && zikaron_glue::container::decode(&bytes).is_err(), "victim: one who sends an open package thinking it sealed");
    let went = ask(&mut h, &format!(r#"{{"do":"VerifyWork","path":"{sealed}","work":"","file":"","thenTo":""}}"#));
    assert!(ok(&went), "a package on this phone's own list is taken by its place: {went:?}");
    quiet(&mut h);
    assert_eq!(said(&page(&mut h, "verify", "{}"), "more.kitFailed.code"), "ADDRESSED_NOT_RECIPIENT", "victim: a package that opens for somebody it was not sealed to");

    let work = sha(&one);
    let grant = granted(&mut h, &Granting { grantee: HER, work: &work, terms: &sha(b"terms"), window: Some((NOW - 5, NOW + 86_400)) });
    let sent = ask(&mut h, &format!(r#"{{"do":"ExportGrantFile","id":"{grant}","to":"","original":"{}","sealTo":""}}"#, outs[0]));
    assert!(ok(&sent), "{sent:?}");
    let all = quiet(&mut h);
    let file = all.iter().map(|x| said(x, "path")).find(|p| p.ends_with(".zkgrant")).unwrap_or_else(|| panic!("{all:?}")).to_string();
    let into = std::path::Path::new(&h.room("pick").expect("a room")).join("from an author.zkgrant").display().to_string();
    std::fs::copy(&file, &into).expect("handed in");
    assert_eq!((h.what_is(&into), h.what_is(&file)), ("grant", "other"), "only what was handed in is told");

    assert!(ok(&ask(&mut h, r#"{"do":"SwitchRole","to":"grantee"}"#)));
    quiet(&mut h);
    let add = page(&mut h, "held", &format!(r#"{{"add":"{into}"}}"#));
    assert_eq!(said(&add, "more.add.kind"), "ok", "{add:?}");
    let took = ask(&mut h, &format!(r#"{{"do":"ImportGrant","path":"{into}"}}"#));
    assert!(ok(&took), "{took:?}");
    quiet(&mut h);
    let mine = page(&mut h, "held", &format!(r#"{{"open":"{grant}"}}"#));
    assert!(on(member(&mine, "more.one"), "notMine"), "victim: one who relies on a grant made out to somebody else: {mine:?}");
    let name = said(&mine, "shown.detail.name").to_string();
    h.set_notes(&grant, "the night one", "a friend").expect("noted");
    let noted = page(&mut h, "held", &format!(r#"{{"open":"{grant}"}}"#));
    assert_eq!((said(&noted, "shown.detail.name"), said(&noted, "shown.detail.issuer")), ("the night one", "a friend"));
    h.set_notes(&grant, "", "a friend").expect("noted");
    let back = page(&mut h, "held", &format!(r#"{{"open":"{grant}"}}"#));
    assert_eq!((said(&back, "shown.detail.name"), said(&back, "shown.detail.issuer")), (name.as_str(), "a friend"), "victim: one whose note cannot be taken back");
    assert!(h.set_notes("0x00", "", "").is_err());

    let up = std::path::Path::new(&h.room("up").expect("a room")).join("from an author.zkgrant").display().to_string();
    std::fs::copy(&file, &up).expect("handed in");
    assert!(ok(&ask(&mut h, &format!(r#"{{"do":"SetUpstream","grant":"{grant}","dir":"{up}"}}"#))));
    let set = page(&mut h, "held", &format!(r#"{{"open":"{grant}"}}"#));
    assert_eq!(said(&set, "more.one.dirName"), "from an author.zkgrant", "{set:?}");
    assert!(said(&set, "shown.detail.dir").contains("/kept/up/"), "what is set stays past the next start");
    let _ = std::fs::remove_dir_all(&r);
}
