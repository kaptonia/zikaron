use app::action::{apply, Action, Applied};
use zikaron_ui::egui;

const W: f32 = 1180.0;
const H: f32 = 760.0;

const MUST: &[&str] = &[
    "persona-consent",
    "cli-pass",
    "persona-name",
    "persona-account",
    "persona-key",
    "persona-release",
    "persona-home",
    "id-primary",
    "id-pin",
    "id-backup",
    "id-delete",
    "bk-export",
    "bk-restore",
    "bk-new-pin",
    "cli-alone",
];

#[test]
fn every_sheet_is_as_tall_as_what_it_holds_and_shows_no_scroll_bar() {
    if super::alone_in(module_path!(), "every_sheet_is_as_tall_as_what_it_holds_and_shows_no_scroll_bar") {
        return;
    }
    super::vault_open();
    let ctx = egui::Context::default();
    let mut s = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let dir = std::env::temp_dir().join(format!("zk-sheet-geometry-sheets-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    super::seated(&mut s, &dir);
    answers!(apply(&mut s, Action::OpenHome { root: dir.display().to_string() }), Applied::Homed { .. });
    answers!(apply(&mut s, Action::Genesis { statement: "sheets".into() }), Applied::Genesised { .. });
    let _ = apply(&mut s, Action::ReadIdentities);
    let mut seen: Vec<String> = Vec::new();
    let mut wrong: Vec<String> = Vec::new();
    let mut grey: Vec<String> = Vec::new();
    let mut cut: Vec<String> = Vec::new();
    let mut feet: Vec<String> = Vec::new();
    let meant_short = |t: &str, hovered: &[String]| {
        let body = t.strip_prefix("zikaron:").unwrap_or(t);
        body.strip_prefix("0x").is_some_and(|h| !h.is_empty() && h.bytes().all(|b| b.is_ascii_hexdigit())) || hovered.iter().any(|h| h == t)
    };
    for lang in app::lang::Lang::ALL {
    app::lang::set(lang);
    for role in [app::roles::Role::Author, app::roles::Role::Grantee] {
        s.settings.role = role;
        for sc in app::window::scenes(role) {
            let feet_before = zikaron_ui::probe::feet_out().len();
            let (back, g) = app::window::probe_geometry(&ctx, s, sc, W, H);
            s = back;
            for o in zikaron_ui::probe::feet_out().into_iter().skip(feet_before) {
                feet.push(format!("{lang:?} {}: {} keys laid {:?} in a row {:?}", sc.name(), o.id, o.laid, o.row));
            }
            for (on_sheet, text) in &g.grey_keys {
                if *on_sheet {
                    grey.push(format!("{lang:?} {}: {text}", sc.name()));
                }
            }
            for (on_sheet, text) in &g.cut_short {
                if !meant_short(text, &g.whole_on_hover) {
                    cut.push(format!("{lang:?} {} ({}): {text}", sc.name(), if *on_sheet { "sheet" } else { "page" }));
                }
            }
            for sh in &g.sheets {
                let id = sh.id.clone();
                if !seen.contains(&id) {
                    seen.push(id.clone());
                }
                if !sh.content.is_finite() || sh.content > sh.room || sh.bar || (sh.card.height() - sh.content).abs() > 1.0 {
                    wrong.push(format!("{} ({}): card {} high, content {}, room {}, bar {}", id, sc.name(), sh.card.height(), sh.content, sh.room, sh.bar));
                }
            }
        }
    }
    }
    assert!(wrong.is_empty(), "sheets not as tall as their content, or scrolling: {wrong:#?}");
    assert!(grey.is_empty(), "a sheet's key grey with no why: {grey:#?}");
    assert!(cut.is_empty(), "words cut short: {cut:#?}");
    assert!(feet.is_empty(), "a sheet's keys laid past its row of keys: {feet:#?}");
    for m in MUST {
        assert!(seen.iter().any(|x| x == m), "{m} read (seen: {seen:?})");
    }
}

fn sheets_shell(ctx: &egui::Context, tag: &str) -> app::shell::Shell {
    super::vault_open();
    let mut s = app::shell::Shell::boot(zikaron_ui::skin::dress(ctx));
    let dir = std::env::temp_dir().join(format!("zk-sheet-geometry-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    super::seated(&mut s, &dir);
    answers!(apply(&mut s, Action::OpenHome { root: dir.display().to_string() }), Applied::Homed { .. });
    answers!(apply(&mut s, Action::Genesis { statement: "sheets".into() }), Applied::Genesised { .. });
    let _ = apply(&mut s, Action::ReadIdentities);
    super::write_on(&mut s.settings, 11_155_111, app::key::Address::parse("0xc29410b882c4c3b77e33659d2f06ac563e7b08a3"));
    s
}

fn text_at(g: &app::window::Geometry, words: &str) -> Option<egui::Rect> {
    g.texts.iter().find(|(t, _)| t == words).map(|(_, r)| *r)
}

#[test]
fn a_lone_value_on_a_sheet_row_stands_at_its_left_edge() {
    if super::alone_in(module_path!(), "a_lone_value_on_a_sheet_row_stands_at_its_left_edge") {
        return;
    }
    let ctx = egui::Context::default();
    let mut s = sheets_shell(&ctx, "lone");
    let mut seen = 0;
    for lang in app::lang::Lang::ALL {
        app::lang::set(lang);
        for (scene, title, value) in [
            ("PersonaRelease", app::lang::t(app::lang::Key::FaceSummaryRelease).to_string(), "github \u{b7} geometry".to_string()),
            ("PersonaReleaseLong", app::lang::t(app::lang::Key::FaceSummaryRelease).to_string(), app::window::LONG_RELEASE.to_string()),
        ] {
            let Some(sc) = app::window::scenes(app::roles::Role::Author).into_iter().find(|sc| sc.name().starts_with(&format!("sheet {scene} "))) else { panic!("{scene} among the scenes") };
            let (back, g) = app::window::probe_geometry(&ctx, s, sc, W, H);
            s = back;
            let card = g.sheets.iter().map(|sh| sh.card).last().unwrap_or_else(|| panic!("{lang:?} {scene}: a sheet drawn"));
            let on_card = |words: &str| g.texts.iter().find(|(t, r)| t == words && card.contains(r.center())).map(|(_, r)| *r);
            let (Some(t), Some(v)) = (on_card(&title), on_card(&value)) else { panic!("{lang:?} {scene}: title {title:?} and value {value:?} drawn on the sheet: {:?}", g.texts.iter().map(|(t, _)| t).collect::<Vec<_>>()) };
            assert!((v.left() - t.left()).abs() <= 1.0, "{lang:?} {scene}: the value at the left edge ({}), level with the title ({})", v.left(), t.left());
            if scene == "PersonaReleaseLong" {
                assert!(v.height() > 30.0, "{lang:?} {scene}: the long value wrapped over its lines ({})", v.height());
                assert!(v.right() <= card.right(), "{lang:?} {scene}: the long value within the card ({} ≤ {})", v.right(), card.right());
            }
            seen += 1;
        }
    }
    assert_eq!(seen, 4);
}

#[test]
fn the_home_sheet_lists_its_chains_as_radio_rows_and_a_chain_not_entered_takes_no_press() {
    if super::alone_in(module_path!(), "the_home_sheet_lists_its_chains_as_radio_rows_and_a_chain_not_entered_takes_no_press") {
        return;
    }
    let ctx = egui::Context::default();
    let mut s = sheets_shell(&ctx, "radio");
    for lang in app::lang::Lang::ALL {
        app::lang::set(lang);
        let Some(sc) = app::window::scenes(app::roles::Role::Author).into_iter().find(|sc| sc.name().starts_with("sheet PersonaHome ")) else { panic!("PersonaHome among the scenes") };
        let (back, g) = app::window::probe_geometry(&ctx, s, sc, W, H);
        s = back;
        let card = g.sheets.iter().map(|sh| sh.card).last().unwrap_or_else(|| panic!("{lang:?}: a sheet drawn"));
        let name = app::readnets::chain_name(11_155_111, None);
        let Some(v) = g.texts.iter().find(|(t, r)| *t == name && card.contains(r.center())).map(|(_, r)| *r) else { panic!("{lang:?}: the chain drawn: {:?}", g.texts.iter().map(|(t, _)| t).collect::<Vec<_>>()) };
        let title = app::lang::t(app::lang::Key::PsOpen).to_string();
        let t = g.texts.iter().find(|(x, r)| *x == title && card.contains(r.center())).map(|(_, r)| *r).unwrap_or_else(|| panic!("{lang:?}: the title drawn"));
        assert!(v.left() > t.left() + 30.0, "{lang:?}: the chain's name stands right of its radio dot ({} against the title's {})", v.left(), t.left());
        let first = app::lang::t(app::lang::Key::PsEnterFirst).to_string();
        assert!(g.texts.iter().any(|(x, r)| *x == first && card.contains(r.center())), "{lang:?}: a chain whose book holds no key in office says to enter it first");
        assert!(g.texts.iter().all(|(x, _)| !x.contains("抹不掉") && !x.contains("never erased")), "{lang:?}: no line saying it is public for good");
    }
    app::lang::set(app::lang::Lang::Zh);
}

#[test]
fn the_role_cells_say_how_a_role_is_written_and_no_cell_is_written_in_ahead() {
    if super::alone_in(module_path!(), "the_role_cells_say_how_a_role_is_written_and_no_cell_is_written_in_ahead") {
        return;
    }
    let ctx = egui::Context::default();
    let mut s = sheets_shell(&ctx, "roles");
    for lang in app::lang::Lang::ALL {
        app::lang::set(lang);
        let rule = app::lang::t(app::lang::Key::PsRoleRule).to_string();
        for (scene, ruled) in [("PersonaKeyOther", true), ("ConsentBad", true), ("PersonaAccount", false), ("PersonaName", false)] {
            let Some(sc) = app::window::scenes(app::roles::Role::Author).into_iter().find(|sc| sc.name().starts_with(&format!("sheet {scene} "))) else { panic!("{scene} among the scenes") };
            let (back, g) = app::window::probe_geometry(&ctx, s, sc, W, H);
            s = back;
            let card = g.sheets.iter().map(|sh| sh.card).last().unwrap_or_else(|| panic!("{lang:?} {scene}: a sheet drawn"));
            let on_card: Vec<&String> = g.texts.iter().filter(|(_, r)| card.contains(r.center())).map(|(t, _)| t).collect();
            assert_eq!(on_card.iter().any(|t| **t == rule), ruled, "{lang:?} {scene}: the role cell's rule beside its name: {on_card:?}");
            assert!(on_card.iter().all(|t| !["payout", "github"].contains(&t.as_str())), "{lang:?} {scene}: no cell written in ahead: {on_card:?}");
            assert!(on_card.iter().all(|t| !t.contains("抹不掉") && !t.contains("never erased")), "{lang:?} {scene}: no line saying it is public for good: {on_card:?}");
        }
    }
    app::lang::set(app::lang::Lang::Zh);
}

#[test]
fn the_kit_pages_keys_stand_under_the_left_cards_at_their_right_edge() {
    if super::alone_in(module_path!(), "the_kit_pages_keys_stand_under_the_left_cards_at_their_right_edge") {
        return;
    }
    let ctx = egui::Context::default();
    let mut s = sheets_shell(&ctx, "kitkeys");
    for lang in app::lang::Lang::ALL {
        app::lang::set(lang);
        let go = app::lang::t(app::lang::Key::U3KitKey).to_string();
        let back = app::lang::t(app::lang::Key::CfBack).to_string();
        let note = app::lang::t(app::lang::Key::KitNoteLabel).to_string();
        let side = app::lang::t(app::lang::Key::KitsLocal).to_string();
        for width in [W, 760.0] {
            let (b, g) = app::window::probe_geometry(&ctx, s, app::window::Scene::Page(app::nav::Place::View(app::nav::View::Works, app::nav::tab::WORKS_KIT)), width, 1600.0);
            s = b;
            let at = |w: &str| g.texts.iter().find(|(t, _)| t == w).map(|(_, r)| *r).unwrap_or_else(|| panic!("{lang:?} {width}: {w} drawn: {:?}", g.texts.iter().map(|(t, _)| t).collect::<Vec<_>>()));
            let (k, c, n, x) = (at(&go), at(&back), at(&note), at(&side));
            assert!(k.top() > n.bottom() && c.top() > n.bottom(), "{lang:?} {width}: the keys under the left cards ({k:?} {c:?} under {n:?})");
            assert!(c.right() < k.left(), "{lang:?} {width}: cancel, then export, to the right");
            if x.top() < n.top() {
                assert!(k.right() < x.left(), "{lang:?} {width}: side by side, the keys stay in the left column ({k:?} left of {x:?})");
            } else {
                assert!(k.bottom() < x.top(), "{lang:?} {width}: stacked, the keys follow the left column, before the side one ({k:?} above {x:?})");
            }
        }
    }
    app::lang::set(app::lang::Lang::Zh);
}

#[test]
fn showing_released_items_is_kept_in_the_home_and_written_only_when_on() {
    if super::alone_in(module_path!(), "showing_released_items_is_kept_in_the_home_and_written_only_when_on") {
        return;
    }
    super::vault_open();
    use app::action::{apply, Action, Applied};
    assert!(!app::settings::Settings::default().show_released, "off by default");
    let dir = std::env::temp_dir().join(format!("zk-test-released-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let home = app::home::Home::open_or_create(&dir).expect("a home");
    shell.lock = Some(app::lock::take(&home).expect("the lock"));
    shell.home = Some(home);
    let room = shell.home.as_ref().unwrap().dir(app::home::Slot::Settings);
    let file = || app::local::read(&room.join(app::settings::FILE), app::local::Doc::Settings).ok().flatten().map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let before = file();
    match apply(&mut shell, Action::SetShowReleased { on: true }) {
        Applied::ShowReleased(true) => {}
        other => panic!("kept on: {other:?}"),
    }
    assert!(app::settings::Settings::read(shell.home.as_ref().unwrap()).expect("read back").show_released);
    assert!(file().contains("\"showReleased\":true"), "on is written: {}", file());
    match apply(&mut shell, Action::SetShowReleased { on: false }) {
        Applied::ShowReleased(false) => {}
        other => panic!("kept off: {other:?}"),
    }
    assert!(!app::settings::Settings::read(shell.home.as_ref().unwrap()).expect("read back").show_released);
    assert!(!file().contains("showReleased"), "off writes nothing of it: {}", file());
    assert!(!before.contains("showReleased"));
    drop(shell);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_cards_are_counted_up_to_the_entry_followed() {
    let ctx = egui::Context::default();
    let mut s = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let chain = 11_155_111;
    let row = |seq: u64, kind: zikaron_glue::book::Kind, id: &str| app::ledgerx::Row {
        law: zikaron_glue::book::Law::Two,
        seq,
        kind,
        id: id.to_string(),
        prev: None,
        author: String::new(),
        summary: String::new(),
        lamp: app::ledgerx::Lamp::Queued,
        tx: None,
        bytes: 0,
        work: None,
        facts: Default::default(),
        anchored_at: None,
    };
    let id = |b: &str| format!("0x{}", b.repeat(32));
    let (g, r, fa, fb) = (id("01"), id("02"), id("03"), id("04"));
    s.rows = Some((vec![row(0, zikaron_glue::book::Kind::Genesis, &g), row(1, zikaron_glue::book::Kind::History, &r), row(2, zikaron_glue::book::Kind::Face, &fa), row(3, zikaron_glue::book::Kind::Face, &fb)], 0));
    s.seat_chains.insert(fa.clone(), chain);
    s.seat_chains.insert(fb.clone(), chain);
    s.queue.chain = chain;
    let queued = |x: &str| app::queue::Queued { id: x.to_string(), at: 0, step: app::queue::Step::Queued, chain: 0 };
    s.queue.items = vec![queued(&g), queued(&r), queued(&fa), queued(&fb)];
    assert_eq!(s.batches_through(&g), Some(1), "the opening and the record go in one batch");
    assert_eq!(s.batches_through(&r), Some(1));
    assert_eq!(s.batches_through(&fa), Some(2), "a face entry goes alone after them: two cards");
    assert_eq!(s.batches_through(&fb), Some(3), "the next face entry a third");
    assert_eq!(s.batches_through(&id("05")), None, "an entry not in the queue");
    s.queue.items = vec![queued(&fb)];
    assert_eq!(s.batches_through(&fb), Some(1), "alone in the queue: one card");
    s.queue.items = vec![app::queue::Queued { step: app::queue::Step::Submitted { tx: id("aa"), chain, nonce: None }, ..queued(&fa) }, queued(&fb)];
    assert_eq!(s.batches_through(&fb), Some(1), "a batch already out is not counted again");
}

#[test]
fn a_one_sentence_row_on_a_card_stands_whole_over_its_lines() {
    if super::alone_in(module_path!(), "a_one_sentence_row_on_a_card_stands_whole_over_its_lines") {
        return;
    }
    let ctx = egui::Context::default();
    let mut s = sheets_shell(&ctx, "sentence");
    let dir = std::env::temp_dir().join(format!("zk-sheet-geometry-sentence-file-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let file = dir.join("A Record Whose File Name Runs On Long Enough That The Send Card Line Cannot Hold It On One Line.txt");
    std::fs::write(&file, b"sentence").expect("a file");
    let got = app::action::apply_settled(&mut s, Action::RecordWork { note_md: String::new(), files: vec![file.display().to_string()], for_: None });
    let record = match &got {
        Applied::RecordedBatch { ids, stopped: None, .. } if ids.len() == 1 => ids[0].clone(),
        _ => panic!("the long-named record made: {got:?}"),
    };
    let queued: Vec<String> = s.queue.items.iter().map(|q| q.id.clone()).collect();
    assert_eq!(queued.last(), Some(&record), "the record last in the queue: {queued:?}");
    answers!(app::action::apply_settled(&mut s, Action::ReadLedger), Applied::Started(app::task::Kind::Ledger));
    let mut seen = 0;
    for lang in app::lang::Lang::ALL {
        app::lang::set(lang);
        let head = app::lang::t(app::lang::Key::PsSendThen).split("{0}").next().unwrap_or("").to_string();
        let title = app::lang::t(app::lang::Key::U3SendTitle).to_string();
        let Some(sc) = app::window::scenes(app::roles::Role::Author).into_iter().find(|sc| sc.name().starts_with("sheet SendFollows ")) else { panic!("SendFollows among the scenes") };
        let (back, g) = app::window::probe_geometry(&ctx, s, sc, W, H);
        s = back;
        let card = g.sheets.iter().map(|sh| sh.card).last().unwrap_or_else(|| panic!("{lang:?}: a card drawn"));
        let named = s.rows.as_ref().is_some_and(|(rows, _)| rows.iter().any(|r| r.id == record));
        assert!(named && s.queue.items.last().map(|q| q.id.as_str()) == Some(record.as_str()), "{lang:?}: the card drawn with the record last in the queue and in the table read: queue {:?}, table {:?}", s.queue.items.iter().map(|q| q.id.clone()).collect::<Vec<_>>(), s.rows.as_ref().map(|(rows, _)| rows.iter().map(|r| r.id.clone()).collect::<Vec<_>>()));
        let on_card = |pick: &dyn Fn(&str) -> bool| g.texts.iter().find(|(t, r)| pick(t) && card.contains(r.center())).cloned();
        let Some((line, v)) = on_card(&|t: &str| t.starts_with(&head)) else { panic!("{lang:?}: the next-sends line drawn: {:?}", g.texts.iter().map(|(t, _)| t).collect::<Vec<_>>()) };
        let Some((_, t)) = on_card(&|x: &str| x == title) else { panic!("{lang:?}: the card's title drawn") };
        assert!(line.contains("Cannot Hold It On One Line") && !line.contains('\u{2026}'), "{lang:?}: the line whole, not cut short: {line:?}");
        assert!(v.height() > 30.0, "{lang:?}: the line over its lines ({})", v.height());
        assert!((v.left() - t.left()).abs() <= 1.0 && v.right() <= card.right(), "{lang:?}: at the card's left edge ({} / {}), within it", v.left(), t.left());
        seen += 1;
    }
    assert_eq!(seen, 2);
}

#[test]
fn a_form_cards_last_fold_stands_off_its_keys_as_its_fields_stand_off_each_other() {
    if super::alone_in(module_path!(), "a_form_cards_last_fold_stands_off_its_keys_as_its_fields_stand_off_each_other") {
        return;
    }
    let ctx = egui::Context::default();
    let mut s = sheets_shell(&ctx, "fold");
    let mut seen = 0;
    for lang in app::lang::Lang::ALL {
        app::lang::set(lang);
        for role in [app::roles::Role::Author, app::roles::Role::Grantee] {
            s.settings.role = role;
            let sc = app::window::Scene::Page(app::nav::Place::View(app::nav::View::Verify, app::nav::tab::VERIFY_OTHERS));
            let (back, g) = app::window::probe_geometry(&ctx, s, sc, W, H);
            s = back;
            let more = text_at(&g, app::lang::t(app::lang::Key::U3MoreOptions)).expect("the fold drawn");
            let read = text_at(&g, app::lang::t(app::lang::Key::U3ReadIt)).expect("the key drawn");
            let fold = g.rows.iter().map(|(_, r)| *r).find(|r| r.contains(more.center())).expect("the fold's row");
            let key = g.widgets.iter().map(|w| w.rect).filter(|r| r.contains(read.center()) && (r.height() - zikaron_ui::tokens::KEY_H).abs() < 0.5).last().expect("the key's rectangle");
            let words_bottom = fold.center().y + 21.0 / 2.0;
            let gap = key.top() - words_bottom;
            assert!((gap - 20.0).abs() <= 0.5, "{lang:?} {role:?}: the fold's words to the keys {gap}, the stack's gap 20");
            seen += 1;
        }
    }
    assert_eq!(seen, 4);
}

const LEAVES: [app::lang::Key; 8] = [app::lang::Key::CfBack, app::lang::Key::ToastClose, app::lang::Key::OldDataBack, app::lang::Key::WizPrev, app::lang::Key::IdDoClose, app::lang::Key::WizLater, app::lang::Key::RotCancel, app::lang::Key::WizExitGo];

#[test]
fn the_keys_that_leave_a_sheet_stand_at_its_left_foot_and_the_others_at_its_right() {
    if super::alone_in(module_path!(), "the_keys_that_leave_a_sheet_stand_at_its_left_foot_and_the_others_at_its_right") {
        return;
    }
    let ctx = egui::Context::default();
    let mut s = sheets_shell(&ctx, "leave");
    let side = zikaron_ui::tokens::SHEET_SIDE;
    let mut wrong: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut said: Vec<String> = Vec::new();
    for lang in app::lang::Lang::ALL {
        app::lang::set(lang);
        let leaves = LEAVES.map(|k| app::lang::t(k).to_string());
        for sc in app::window::scenes(app::roles::Role::Author).into_iter().filter(|sc| matches!(sc, app::window::Scene::Sheet(..))) {
            let (back, g) = app::window::probe_geometry(&ctx, s, sc, W, H);
            s = back;
            let Some(sheet) = g.sheets.last() else { continue };
            let card = sheet.card;
            let foot = egui::Rect::from_min_max(egui::pos2(card.left(), card.bottom() - 22.0 - zikaron_ui::tokens::KEY_H), card.max);
            let keys: Vec<egui::Rect> = g.widgets.iter().filter(|w| foot.contains(w.rect.center()) && w.rect.height() <= zikaron_ui::tokens::KEY_H + 1.0 && w.click && w.order == "Foreground").map(|w| w.rect).collect();
            let words: Vec<(&String, egui::Rect)> = g.texts.iter().filter(|(t, r)| leaves.contains(t) && foot.contains(r.center())).map(|(t, r)| (t, *r)).collect();
            let (left, right): (Vec<egui::Rect>, Vec<egui::Rect>) = keys.into_iter().partition(|k| words.iter().any(|(_, w)| k.contains(w.center())));
            let (Some(from), Some(to)) = (left.iter().map(|k| k.left()).reduce(f32::min), left.iter().map(|k| k.right()).reduce(f32::max)) else { continue };
            if !seen.contains(&sheet.id) {
                seen.push(sheet.id.clone());
            }
            said.extend(words.iter().map(|(t, _)| t.to_string()));
            if (from - card.left() - side).abs() > 1.0 {
                wrong.push(format!("{lang:?} {}: the leaving keys begin at {from} in a sheet from {}", sheet.id, card.left()));
            }
            if right.iter().any(|k| k.left() < to + zikaron_ui::sheet::LEAVE_APART - 0.5) {
                wrong.push(format!("{lang:?} {}: another key beside or left of them: {right:?} against {left:?}", sheet.id));
            }
            let all: Vec<egui::Rect> = left.iter().chain(&right).copied().collect();
            for (i, a) in all.iter().enumerate() {
                if all[i + 1..].iter().any(|b| a.shrink(0.5).intersects(b.shrink(0.5))) {
                    wrong.push(format!("{lang:?} {}: two keys on one another: {all:?}", sheet.id));
                }
            }
            let last = g.texts.iter().filter(|(_, r)| foot.contains(r.center()) && r.left() > to).map(|(_, r)| r.right()).reduce(f32::max);
            if let (false, Some(last)) = (right.is_empty(), last) {
                if card.right() - side - last > zikaron_ui::tokens::KEY_PAD_X + 24.0 {
                    wrong.push(format!("{lang:?} {}: the last key's words end at {last} in a sheet to {}", sheet.id, card.right()));
                }
            }
        }
        for (k, t) in LEAVES.iter().zip(&leaves) {
            assert!(said.contains(t), "{lang:?}: a sheet with {k:?} read");
        }
    }
    app::lang::set(app::lang::Lang::Zh);
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(seen.len() >= 35, "sheets with a leaving key read: {seen:?}");
}

#[test]
fn the_keys_that_leave_a_sheet_are_laid_in_one_place() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/window");
    let names = ["Key::CfBack", "Key::ToastClose", "Key::OldDataBack", "Key::WizPrev", "Key::IdDoClose", "Key::WizLater)", "Key::RotCancel)", "Key::WizExitGo"];
    let mut own = Vec::new();
    for e in std::fs::read_dir(&dir).expect("the window's files").chain(std::fs::read_dir(dir.with_file_name("shown")).expect("what the window shows")).flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name == "probes.rs" || name == "drive.rs" {
            continue;
        }
        let text = std::fs::read_to_string(e.path()).unwrap_or_default();
        for l in text.lines().filter(|l| names.iter().any(|n| l.contains(n)) && !l.contains("foot_leave(")) {
            own.push(format!("{name}: {}", l.trim()));
        }
    }
    own.sort();
    let pages = ["about.rs: Act::Close =>", "alerts.rs: return bar(\"old\"", "mod.rs: self.toasts.set_labels(", "settings.rs: key: Some(", "wizard.rs: } else if back.is_some()"];
    assert_eq!(own.len(), pages.len(), "the keys that leave a sheet or a page go through foot_leave; what is neither is these: {own:#?}");
    for (l, p) in own.iter().zip(pages) {
        assert!(l.starts_with(p), "{l} against {p}");
    }
}

#[test]
fn no_window_file_draws_a_notices_ground_of_its_own() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/window");
    for e in std::fs::read_dir(&dir).expect("the window's files").flatten() {
        let text = std::fs::read_to_string(e.path()).unwrap_or_default();
        assert!(!text.contains("Frame::new().fill("), "{}: a notice takes its ground from states::told, which draws none inside a card or a sheet", e.path().display());
    }
}

#[test]
fn the_ledger_to_fetch_is_chosen_on_a_row_with_its_key_at_the_end_and_no_box_in_the_card() {
    if super::alone_in(module_path!(), "the_ledger_to_fetch_is_chosen_on_a_row_with_its_key_at_the_end_and_no_box_in_the_card") {
        return;
    }
    let ctx = egui::Context::default();
    let mut s = sheets_shell(&ctx, "fetch");
    let place = app::nav::Place::Settings(app::nav::Section::Data);
    for lang in app::lang::Lang::ALL {
        app::lang::set(lang);
        let (none, pick) = (app::lang::t(app::lang::Key::PickNone).to_string(), app::lang::t(app::lang::Key::PickFile).to_string());
        for width in [W, 760.0] {
            s.unfetched = Some(app::restorex::State::Unfetched);
            let (back, g) = app::window::probe_geometry(&ctx, s, app::window::Scene::Page(place), width, H);
            s = back;
            let at = |w: &str| g.texts.iter().find(|(t, _)| t == w).map(|(_, r)| *r).unwrap_or_else(|| panic!("{lang:?} {width}: {w} drawn: {:?}", g.texts.iter().map(|(t, _)| t).collect::<Vec<_>>()));
            let (n, k) = (at(&none), at(&pick));
            assert!((n.center().y - k.center().y).abs() <= 2.0, "{lang:?} {width}: one row: {n:?} {k:?}");
            assert!(n.right() + 40.0 < k.left(), "{lang:?} {width}: the name at the left, the key at the end: {n:?} {k:?}");
            let typed = g.widgets.iter().filter(|w| w.click && w.drag && w.rect.y_range().contains(n.center().y) && w.rect.x_range().contains(n.center().x) && (zikaron_ui::tokens::INPUT_H - 1.0..60.0).contains(&w.rect.height())).count();
            assert_eq!(typed, 0, "{lang:?} {width}: no cell to type in on the row");
        }
    }
    app::lang::set(app::lang::Lang::Zh);
}

fn sheet_scenes(role: app::roles::Role) -> Vec<app::window::Scene> {
    app::window::scenes(role).into_iter().filter(|sc| matches!(sc, app::window::Scene::Sheet(..))).collect()
}

#[test]
fn what_is_under_a_sheets_title_stands_off_it_by_one_measure() {
    if super::alone_in(module_path!(), "what_is_under_a_sheets_title_stands_off_it_by_one_measure") {
        return;
    }
    let ctx = egui::Context::default();
    let mut s = sheets_shell(&ctx, "title");
    let mut wrong: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for lang in app::lang::Lang::ALL {
        app::lang::set(lang);
        for role in [app::roles::Role::Author, app::roles::Role::Grantee] {
            s.settings.role = role;
            for sc in sheet_scenes(role) {
                let name = sc.name();
                let (back, g) = app::window::probe_geometry(&ctx, s, sc, W, H);
                s = back;
                let Some(sheet) = g.sheets.last() else { continue };
                let card = sheet.card;
                let line = zikaron_ui::tokens::Type::Sheet.line();
                let inside = |r: &egui::Rect| card.expand(1.0).contains_rect(*r) && r.width() > 0.0;
                let Some(title) = g.texts.iter().filter(|(_, r)| inside(r) && (r.top() - card.top() - 22.0).abs() < 4.0 && r.height() >= line - 2.0).map(|(_, r)| *r).next() else { continue };
                let sub = g.texts.iter().find(|(t, r)| inside(r) && t == app::lang::t(app::lang::Key::MirrorNote)).map(|(_, r)| *r);
                let from = sub.map_or(title.bottom(), |r| r.bottom());
                let words = g.texts.iter().zip(&g.text_clips).filter(|(_, clip)| card.expand(1.0).contains_rect(**clip)).map(|(t, _)| t).map(|(t, r)| (format!("the words {t}"), *r));
                let keys = g.widgets.iter().filter(|w| w.order == "Foreground" && w.rect.width() < card.width() - 1.0).map(|w| (format!("a widget {:?}", w.rect), w.rect));
                let boxes = g.cards.iter().chain(&g.rows).map(|(n, r)| (format!("the box {n}"), *r));
                let next = words.chain(keys).chain(boxes).filter(|(_, r)| inside(r) && r.top() >= from - 0.5).min_by(|a, b| a.1.top().total_cmp(&b.1.top()));
                let Some((what, next)) = next.map(|(w, r)| (w, r.top())) else { continue };
                let form = format!("{lang:?} {role:?} {} ({name}){}", sheet.id, if sub.is_some() { ", with a line under its title" } else { "" });
                println!("GAP {:.1} {form}: {what}", next - from);
                seen.push(sheet.id.clone());
                if next - from < zikaron_ui::sheet::TITLE_APART - 1.0 {
                    wrong.push(format!("{form}: {what} {:.1} under its title", next - from));
                }
            }
        }
    }
    app::lang::set(app::lang::Lang::Zh);
    seen.sort();
    seen.dedup();
    assert!(wrong.is_empty(), "victim: one whose first label sits against the sheet's title: {wrong:#?}");
    assert!(seen.len() >= 35, "sheets read: {seen:?}");
}
