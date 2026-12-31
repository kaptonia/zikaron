use super::probe_shell;

#[test]
fn a_passcode_part_filled_moves_on_by_itself() {
    if super::alone_in(module_path!(), "a_passcode_part_filled_moves_on_by_itself") {
        return;
    }
    let ctx = zikaron_ui::egui::Context::default();
    let shell = probe_shell(&ctx);
    let (_, (at_new, at_again)) = app::window::probe_pin_moves_on(&ctx, shell, "A1b2C3d4", "Q7w8E9r0", 1180.0, 800.0);
    assert!(at_new, "the old passcode whole: the sheet stands at the new one by itself");
    assert!(at_again, "the new one whole: the sheet stands at \"again\" by itself");
}

#[test]
fn an_identity_is_named_in_one_place_everywhere() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let dir = src.join("window");
    let mut got: Vec<(String, usize)> = Vec::new();
    for e in std::fs::read_dir(&dir).expect("window").chain(std::fs::read_dir(src.join("shown")).expect("shown")).flatten() {
        let p = e.path();
        let text = std::fs::read_to_string(&p).expect("a source file");
        let n = super::code_only(&text).matches("t(Key::Unnamed)").count();
        if n > 0 {
            got.push((p.file_name().unwrap().to_string_lossy().to_string(), n));
        }
    }
    got.sort();
    assert_eq!(got, vec![("home.rs".to_string(), 1), ("persona.rs".to_string(), 1), ("said.rs".to_string(), 2), ("words.rs".to_string(), 2)], "where \"unnamed\" is written");
    let chrome = super::code_only(&std::fs::read_to_string(dir.join("chrome.rs")).expect("chrome"));
    assert_eq!(chrome.matches("super::identity::id_name(").count(), 1, "the chip's menu");
    let home = super::code_only(&std::fs::read_to_string(src.join("shown/home.rs")).expect("home"));
    assert_eq!(home.matches(".map(id_name)").count() + home.matches("id_name(").count(), 1, "the chip");
}

#[test]
fn a_setting_rows_typing_belongs_to_its_home() {
    if super::alone_in(module_path!(), "a_setting_rows_typing_belongs_to_its_home") {
        return;
    }
    let ctx = zikaron_ui::egui::Context::default();
    let shell = super::probe_shell(&ctx);
    let (_, (stood, gone)) = app::window::probe_setting_rows_follow(&ctx, shell, 1180.0, 800.0);
    assert!(stood, "on the same seat the typing and \"saved\" stand");
    assert!(gone, "on the other seat both are gone");
}

fn author(tag: &str) -> (app::shell::Shell, std::path::PathBuf) {
    let at = std::env::temp_dir().join(format!("zk-author-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir_all(&at).expect("a scratch folder");
    super::vault_open();
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    super::seated(&mut shell, &at.join("author"));
    assert!(matches!(app::action::apply(&mut shell, app::action::Action::OpenHome { root: at.join("author").display().to_string() }), app::action::Applied::Homed { .. }));
    let _ = app::action::apply_settled(&mut shell, app::action::Action::Genesis { statement: "an author's ledger".into() });
    (shell, at)
}

#[test]
fn the_identity_card_names_the_writing_chain_in_its_middle_cell() {
    if super::alone_in(module_path!(), "the_identity_card_names_the_writing_chain_in_its_middle_cell") {
        return;
    }
    let (mut s, _) = author("idcard");
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let place = app::nav::Place::Settings(app::nav::Section::Keys);
    s.settings.drop_write();
    let (mut s, g) = app::window::probe_geometry(&ctx, s, app::window::Scene::Page(place), 1180.0, 760.0);
    let has = |g: &app::window::Geometry, w: &str| g.texts.iter().any(|(x, _)| x == w);
    assert!(has(&g, app::lang::t(app::lang::Key::ChainTagWrite)) && has(&g, app::lang::t(app::lang::Key::SetNetworkNone)), "no writing chain yet: said so");
    assert!(!has(&g, app::lang::t(app::lang::Key::IdGas)), "no gas cell on the identity card");
    super::write_on(&mut s.settings, 11_155_111, None);
    let (_, g) = app::window::probe_geometry(&ctx, s, app::window::Scene::Page(place), 1180.0, 760.0);
    assert!(has(&g, app::lang::t(app::lang::Key::DeploySepolia)), "the writing chain by its name");
}
