mod common;

use app::update::{Asset, Phase, Ready, Release, Summed};
use common::*;
use std::sync::{Arc, Mutex};

const NAME: &str = "ZIKARON-9.0.0-android-arm64.apk";

fn release() -> Release {
    let asset = |name: &str| Asset { name: name.into(), url: "http://127.0.0.1:9/x".into(), size: 9 };
    Release { version: (9, 0, 0, 0), published: "2030-01-01".into(), package: asset(NAME), sums: asset("SHA256SUMS.txt"), kit: Some(asset("ZIKARON-9.0.0.zikaron")) }
}

fn state(h: &mut app::handset::Hand) -> zikaron::json::Value {
    look(h, "settings", "{}").member("update").cloned().expect("the update row")
}

fn tapped(h: &mut app::handset::Hand) {
    ask(h, r#"{"do":"OpenUpdate"}"#);
}

#[test]
fn a_package_leaves_for_the_installer_only_as_it_was_checked_and_how_it_ended_is_said() {
    let r = root("update");
    let handed: Arc<Mutex<Vec<String>>> = Arc::default();
    let (kept, answer) = (handed.clone(), Arc::new(Mutex::new(None::<String>)));
    let says = answer.clone();
    app::platform::hosted::set_installer(move |p| {
        kept.lock().unwrap().push(p.to_string());
        says.lock().unwrap().clone().map_or(Ok(()), Err)
    });
    let mut h = hand_with_a_ledger(&r);
    let dir = app::update::dir_in(&app::home::machine_dir().expect("the machine folder"));
    std::fs::create_dir_all(&dir).expect("a folder");
    let at = dir.join(NAME);
    let bytes = b"a package";
    let ready = || Phase::Ready(Ready { version: (9, 0, 0, 0), path: at.clone(), digest: sha(bytes), block: 7 });

    for phase in [Phase::Found(release()), Phase::Unverified(release()), Phase::Failed { release: release(), sums: true }, Phase::Failed { release: release(), sums: false }] {
        std::fs::write(&at, bytes).expect("written");
        h.shell.update.phase = phase;
        tapped(&mut h);
        assert!(handed.lock().unwrap().is_empty(), "victim: one who installs what was never checked on chain");
        assert_ne!(said(&state(&mut h), "key.does"), "OpenUpdate");
    }
    std::fs::write(&at, b"b package").expect("changed on disk");
    h.shell.update.phase = ready();
    tapped(&mut h);
    assert!(handed.lock().unwrap().is_empty() && !at.exists(), "victim: one whose package was changed after it was checked");
    assert!(!said(&state(&mut h), "said").is_empty());

    let other = dir.join("somebody-else.apk");
    std::fs::write(&other, bytes).expect("written");
    h.shell.update.phase = Phase::Summed(Summed { version: (9, 0, 0, 1), path: other, digest: sha(bytes) });
    tapped(&mut h);
    assert!(handed.lock().unwrap().is_empty(), "a file that is not this app's package by name is no package");

    std::fs::write(&at, bytes).expect("written");
    h.shell.update.phase = ready();
    *answer.lock().unwrap() = Some("allow".into());
    tapped(&mut h);
    assert!(on(&state(&mut h), "allow") && said(&state(&mut h), "said").is_empty(), "it says where to allow it");
    *answer.lock().unwrap() = None;
    tapped(&mut h);
    assert_eq!(handed.lock().unwrap().last().map(String::as_str), at.to_str());
    assert!(!on(&state(&mut h), "allow"));
    h.installed(3, "");
    let after = state(&mut h);
    assert_eq!((said(&after, "state"), said(&after, "said")), ("ready", "Not installed · the package is kept"));

    h.shell.update.phase = Phase::Fetching(release());
    h.turn(now_ms());
    h.shell.update.phase = Phase::Unreached;
    h.turn(now_ms());
    let cut = state(&mut h);
    assert_eq!((said(&cut, "state"), said(&cut, "key.does")), ("broken", "FetchUpdate"), "a download cut off is taken up without looking for it again: {cut:?}");

    let here = app::update::here();
    app::update::write_kept(&dir, &app::update::Kept { version: Some(here), package: Some(NAME.into()), digest: Some(sha(bytes)), verified: true, block: Some(7), ..Default::default() }).expect("kept");
    drop(h);
    let mut h = hand(&r);
    assert_eq!(said(&state(&mut h), "state"), "updated", "victim: one who cannot tell whether the update is on");
    let _ = std::fs::remove_dir_all(&r);
}
