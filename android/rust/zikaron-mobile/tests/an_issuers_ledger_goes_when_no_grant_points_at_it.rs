mod common;

use common::*;
use std::path::{Path, PathBuf};

const ONE: &str = "0x1111111111111111111111111111111111111111111111111111111111111111";
const TWO: &str = "0x2222222222222222222222222222222222222222222222222222222222222222";

fn brought(h: &app::handset::Hand) -> PathBuf {
    let at = PathBuf::from(h.room("up").expect("a room")).join("their ledger");
    std::fs::create_dir(&at).expect("a folder");
    std::fs::write(at.join("MANIFEST.json"), b"their entries").expect("copied in");
    at
}

fn points(h: &mut app::handset::Hand, grant: &str, at: &str) {
    let a = ask(h, &format!(r#"{{"do":"SetUpstream","grant":"{grant}","dir":"{at}"}}"#));
    assert!(ok(&a), "{a:?}");
    quiet(h);
}

fn set(h: &mut app::handset::Hand, grant: &str) -> PathBuf {
    let at = brought(h);
    points(h, grant, &at.display().to_string());
    at
}

fn whole(at: &Path) -> bool {
    at.join("MANIFEST.json").is_file()
}

fn rooms(r: &Path) -> usize {
    std::fs::read_dir(r.join("kept/up")).expect("the ledgers given").count()
}

fn another_identity(h: &mut app::handset::Hand) {
    assert!(ok(&ask(h, r#"{"do":"NewIdentity"}"#)));
    let (words, picks) = (h.shown_words(), h.shell.new_words.as_ref().expect("new words").picks);
    let answers: Vec<String> = picks.iter().map(|i| format!(r#"[{i},"{}"]"#, words[*i])).collect();
    let a = ask(h, &format!(r#"{{"do":"ConfirmIdentity","answers":[{}],"label":"u","network":"custom"}}"#, answers.join(",")));
    assert!(ok(&a), "{a:?}");
    quiet(h);
}

#[test]
fn a_ledger_given_for_a_grant_is_on_the_phone_only_while_a_grant_points_at_it() {
    let r = root("up");
    let mut h = hand_with_a_ledger(&r);

    let first = set(&mut h, ONE);
    let other = set(&mut h, TWO);
    let second = set(&mut h, ONE);
    assert!(!first.exists(), "victim: one who gave another ledger for a grant and still carries the first, on no screen, with nothing to delete it by");
    assert!(whole(&second) && whole(&other), "victim: a grant whose issuer's ledger went with another's");
    points(&mut h, ONE, &second.display().to_string());
    assert!(whole(&second), "the same ledger given again stays");
    points(&mut h, ONE, "");
    assert!(!second.exists(), "victim: one who cleared the ledger of somebody else and still carries it");
    assert!(whole(&other));
    assert_eq!(rooms(&r), 1);

    let left = brought(&h);
    drop(h);
    app::keybox::lock();
    let h = hand(&r);
    assert!(whole(&other) && whole(&left), "locked, nobody can tell which is which");
    let mut h = again(h, &r);
    assert!(!left.exists(), "victim: one whose app was killed halfway through giving another ledger, and who carries it from then on");
    assert!(whole(&other), "victim: a grant whose issuer's ledger is gone the next day");

    let settings = h.shell.home.as_ref().expect("a home").dir(app::home::Slot::Settings).join(app::settings::FILE);
    assert!(ok(&ask(&mut h, r#"{"do":"SwitchRole","to":"grantee"}"#)));
    quiet(&mut h);
    let grantee = set(&mut h, ONE);
    another_identity(&mut h);
    let here = set(&mut h, ONE);
    let left = brought(&h);
    let mut h = again(h, &r);
    assert!([&other, &grantee, &here].iter().all(|x| whole(x)), "victim: one who opens the app as one identity and loses the ledgers the other one's grants are judged by");
    assert!(!left.exists());
    let last = set(&mut h, ONE);
    assert!(!here.exists() && whole(&last) && whole(&other) && whole(&grantee));

    let left = brought(&h);
    let bytes = std::fs::read(&settings).expect("the first one's settings");
    std::fs::write(&settings, b"not a sealed file").expect("spoiled");
    let h = again(h, &r);
    assert!(whole(&other) && whole(&left), "victim: one whose settings cannot be read today, and whose issuer's ledger was thrown away for it");
    std::fs::write(&settings, bytes).expect("back");
    let _h = again(h, &r);
    assert!(whole(&other) && whole(&last) && whole(&grantee) && !left.exists());
    let _ = std::fs::remove_dir_all(&r);
}
