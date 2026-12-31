use std::path::Path;

#[test]
fn what_is_shown_is_worked_out_without_the_interface_library_except_in_one_place() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/shown");
    let mut seen = 0;
    for e in std::fs::read_dir(&dir).expect("what is shown").flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let code = super::code_only(&std::fs::read_to_string(e.path()).expect("a source file"));
        seen += 1;
        for barred in ["egui", "eframe", "window::"] {
            assert!(!code.contains(barred), "{name} reaches for {barred}: a phone has no canvas to draw on");
        }
        assert!(name == "mod.rs" || !code.contains("zikaron_ui"), "{name} takes the interface library by itself; its few plain values come through mod.rs");
        for starts in ["action::apply(", "apply(&mut", ".note(", ".auto(", ".act("] {
            assert!(!code.contains(starts), "{name} starts work with {starts}: what is shown only reads");
        }
    }
    assert!(seen > 0);
}

#[test]
fn whether_receipts_have_stalled_is_kept_in_one_place() {
    let held: Vec<String> = super::shipped().into_iter().filter(|(_, t)| t.contains("static RECEIPTS_STALLED")).map(|(n, _)| n).collect();
    assert_eq!(held, vec!["shown.rs".to_string()], "a lamp the window sets and one the phone reads would each be a lamp of its own");
}

#[test]
fn the_rows_of_a_key_change_are_worked_out_once_for_the_window_and_the_phone() {
    use app::key::Address;
    use app::lang::{fill1, t, Key};
    use app::rotatex::Stage;
    use app::shown::send::{At, Rotation, StepSaid};
    use app::shown::Mark;
    let window = super::code_only(&std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/window/modals.rs")).expect("a source file"));
    assert!(window.contains(".rotation_rows(") && !window.contains("Key::RotStep"), "the window draws the rows and works none out");
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&zikaron_ui::egui::Context::default()));
    super::write_on(&mut shell.settings, 31337, Some(Address([0x11; 20])));
    let new = Address([0x22; 20]);
    let id = format!("0x{}", "0a".repeat(32));
    let turning = |stage: Stage, given: bool| Rotation { stage, busy: false, held: None, made: (!given).then_some(new), given: given.then_some(new), handed: None, sweep_to: None, current: None, words: true };
    let steps = [Key::RotStepKey, Key::RotStepWrite, Key::RotStepSweep, Key::RotStepChain].map(|k| t(k).to_string());
    let read = |shell: &app::shell::Shell, r: &Rotation| -> Vec<(String, Mark, String)> {
        let rows = app::shown::seen(shell).rotation_rows(r);
        rows.into_iter()
            .map(|x| {
                let said = match x.said {
                    StepSaid::Words(w) => w,
                    StepSaid::Amount(a) => a.shown,
                };
                (x.title, x.mark, said)
            })
            .collect()
    };
    let plain = |marks: [Mark; 4], said: [&str; 4]| -> Vec<(String, Mark, String)> { steps.iter().zip(marks).zip(said).map(|((s, m), x)| (s.clone(), m, x.to_string())).collect() };
    use Mark::{Ok as Yes, Todo, Warn};
    assert!(read(&shell, &turning(Stage::Ready, false)).is_empty());
    assert_eq!(read(&shell, &turning(Stage::Declare { chain: 31337 }, false)), plain([Todo; 4], [""; 4]));
    assert_eq!(read(&shell, &turning(Stage::Unread { chain: 31337, written: false }, false))[0], (steps[0].clone(), Warn, fill1(Key::RotUnread, "31337")));
    assert_eq!(read(&shell, &turning(Stage::Write, false)), plain([Yes, Todo, Todo, Todo], [""; 4]));
    let sweep = Stage::Sweep { chain: 31337, send: Some(2_100_000_000_000_000), then: Some(Box::new(Stage::Anchoring { id: id.clone() })) };
    let send = fill1(Key::RotSweepSend, "0.0021");
    let rows = read(&shell, &turning(sweep.clone(), false));
    assert_eq!((rows[0].1, rows[1].1, rows[2].1, rows[3].1), (Yes, Yes, Todo, Todo));
    assert!(rows[2].2.starts_with(send.trim_end_matches("0.0021")) && rows[2].2.contains("0.0021"), "{rows:?}");
    assert_eq!(app::shown::seen(&shell).rotation_rows(&turning(sweep.clone(), false)).iter().map(|x| x.at).collect::<Vec<_>>(), [At::Step(1), At::Step(2), At::Step(3), At::Step(4)]);
    let handed = read(&shell, &turning(Stage::Anchoring { id: id.clone() }, true));
    assert_eq!(handed.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), [steps[0].as_str(), &steps[1], &steps[3]], "a key given elsewhere has no balance to move here");
    assert!(read(&shell, &turning(Stage::Done, false)).iter().filter(|r| steps.contains(&r.0)).all(|r| r.0 == steps[2] || r.1 == Yes));
    shell.rot_reverted = Some(app::rotatex::Reverted { chain: 31337, step: "declare", tx: id.clone(), used: Some(21_000), limit: 21_000 });
    let rows = read(&shell, &turning(Stage::Declare { chain: 31337 }, false));
    assert_eq!((rows[1].0.as_str(), rows[1].1, rows.len()), (t(Key::RotLastSend), Warn, 5), "the last send's trouble stands under its own step: {rows:?}");
}
