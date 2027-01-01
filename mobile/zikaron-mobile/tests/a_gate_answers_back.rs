mod common;

use common::*;

#[test]
fn what_went_through_the_gate_answers_and_so_does_what_it_stopped() {
    let r = root("gate");
    let mut h = hand_with_a_ledger(&r);
    let to = r.join("kept/mirror").display().to_string();
    h.shell.gate_said = Some(app::action::Applied::Mirrored { path: to.clone(), entries: 3, added: 3, topped_up: false });
    let t = h.turn(now_ms());
    let got = t.applied.iter().find(|a| text(a, "applied") == "Mirrored").unwrap_or_else(|| panic!("victim: one who exported a mirror and heard nothing: {:?}", t.applied));
    assert!(ok(got) && text(got, "path") == to);
    assert!(t.lines.iter().any(|l| text(l, "text") == app::lang::fill2(app::lang::Key::SaidMirrored, "3", "mirror")), "{:?}", t.lines);
    assert!(h.shell.gate_said.is_none(), "taken once");
    assert!(h.turn(now_ms()).applied.is_empty());
    h.shell.commit_settings(|s| s.put_write(31_337, app::key::Address([0x11; 20]), 0, vec!["http://127.0.0.1:9".to_string()])).expect("a node that answers nothing");
    h.shell.endpoints = app::chainx::nodes_of(&h.shell.settings);
    let began = ask(&mut h, &format!(r#"{{"do":"ExportMirror","to":"{to}"}}"#));
    assert_eq!((text(&began, "applied"), text(&began, "kind")), ("Started", "gate"), "{began:?}");
    let back = quiet(&mut h);
    let stopped = back.iter().find(|a| text(a, "kind") == "gate").unwrap_or_else(|| panic!("victim: one whose export was stopped at the gate and heard nothing: {back:?}"));
    assert!(!ok(stopped) && !text(stopped.member("fault").expect("why"), "human").is_empty(), "{stopped:?}");
    assert!(!std::path::Path::new(&to).exists());
    let _ = std::fs::remove_dir_all(&r);
}
