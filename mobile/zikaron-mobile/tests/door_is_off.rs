mod common;

use app::handset::{self, Start};
use std::sync::Arc;

#[test]
fn the_door_is_off_from_boot_and_what_a_start_has_to_say_is_handed_over_once() {
    let r = common::root("door");
    std::fs::create_dir_all(r.join("home/.zikaron-desk.d")).expect("a folder");
    std::fs::write(r.join("home/.zikaron-desk.d").join(app::machine::FILE), b"not the settings").expect("settings that do not read");
    let wake: handset::Wake = Arc::new(|| {});
    let start = Start { root: r.display().to_string(), lang: Some(app::lang::Lang::En), now_ms: common::now_ms() };
    let mut h = handset::boot(&start, wake).expect("boot");
    assert!(h.shell.door_off, "the command line door never opens on the phone");
    let held = h.shell.faults.clone();
    assert!(!held.is_empty(), "the settings did not read");
    let first = h.turn(common::now_ms());
    assert!(first.says());
    let said: Vec<String> = first.lines.iter().map(|l| common::text(l, "text").to_string()).collect();
    assert!(held.iter().all(|f| said.iter().any(|x| x == f.human())), "victim: one whose settings were lost, shown the defaults and told nothing: {said:?}");
    assert!(h.turn(common::now_ms()).lines.is_empty(), "handed over once");
    let _ = std::fs::remove_dir_all(&r);
}
