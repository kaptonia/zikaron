use app::action::{apply, apply_settled, Action, Applied};
use app::lang::{both_of, t, Key, Lang};
use app::roles::Role;
use app::window::{LangFrame, LangStep, Scene};
use zikaron_ui::egui;

const W: f32 = 1180.0;
const H: f32 = 760.0;

fn turned(shell: app::shell::Shell, scene: &str, role: Role) -> (app::shell::Shell, Vec<LangFrame>) {
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let sc: Scene = app::window::scenes(role).into_iter().find(|sc| sc.name().starts_with(&format!("data {scene} "))).unwrap_or_else(|| panic!("{scene} among the scenes"));
    let got = app::window::probe_lang_turn(&ctx, shell, sc, vec![LangStep::Lang(Lang::En), LangStep::Lang(Lang::Zh)], W, H);
    app::lang::set(Lang::Zh);
    got
}

fn unwatched(s: &mut app::shell::Shell) {
    let secs = s.machine.auto_lock_secs;
    answers!(apply_settled(s, Action::SetAutoLock { on: false, secs }), Applied::AutoLockSet { on: false, .. });
}

fn recorded(tag: &str) -> app::shell::Shell {
    super::vault_open();
    let ctx = egui::Context::default();
    let mut s = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let dir = std::env::temp_dir().join(format!("zk-lang-turn-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    super::seated(&mut s, &dir.join("home"));
    answers!(apply(&mut s, Action::OpenHome { root: dir.join("home").display().to_string() }), Applied::Homed { .. });
    answers!(apply(&mut s, Action::Genesis { statement: "turn".into() }), Applied::Genesised { .. });
    let file = dir.join("work.txt");
    std::fs::write(&file, b"work").expect("a file");
    for a in [Action::RecordWork { note_md: "w".into(), files: vec![file.display().to_string()], for_: None }, Action::ReadLedger] {
        let got = apply(&mut s, a);
        if let Applied::Started(k) = got {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
            while s.tasks.in_flight(k) && std::time::Instant::now() < until {
                s.drain();
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            s.drain();
        }
    }
    assert!(s.rows.as_ref().is_some_and(|(r, _)| r.iter().any(|x| x.kind == zikaron_glue::book::Kind::History)), "a recorded work in the rows");
    let _ = apply_settled(&mut s, Action::SetLang { lang: Lang::Zh });
    unwatched(&mut s);
    s
}

fn holds(f: &LangFrame, words: &str) -> bool {
    f.drawn.iter().any(|d| d == words)
}

#[test]
fn an_other_entry_detail_follows_a_change_of_language() {
    if super::alone_in(module_path!(), "an_other_entry_detail_follows_a_change_of_language") {
        return;
    }
    let s = recorded("other");
    let (rows, row) = {
        let rows = s.rows.as_ref().map(|(r, _)| r.clone()).unwrap_or_default();
        let row = rows.iter().find(|x| x.kind == zikaron_glue::book::Kind::History).cloned().expect("a history row");
        (rows, row)
    };
    let title = both_of(|| format!("#{} \u{b7} {}", row.seq, app::window::row_face_words(&rows, &row, None).0));
    let (_, seen) = turned(s, "OtherEntry", Role::Author);
    assert!(holds(&seen[0], &title.zh), "the detail's title in Chinese: {:?}", seen[0].drawn);
    assert!(holds(&seen[1], &title.en) && !holds(&seen[1], &title.zh), "switched to English, the detail's title follows: {:?}", seen[1].drawn);
    assert!(holds(&seen[2], &title.zh) && !holds(&seen[2], &title.en), "and back: {:?}", seen[2].drawn);
}

#[test]
fn a_refused_node_or_rest_base_says_why_in_the_language_switched_to() {
    if super::alone_in(module_path!(), "a_refused_node_or_rest_base_says_why_in_the_language_switched_to") {
        return;
    }
    let mut s = recorded("net");
    s.commit_settings(|x| {
        super::write_on(x, 11_155_111, None);
        x.rest_on = true;
    })
    .expect("a chain with its REST rows shown");
    let node = both_of(|| t(Key::NetRpcSpace).to_string());
    let rest = both_of(|| t(Key::NetRestBaseBad).to_string());
    let (_, seen) = turned(s, "NetworkRefused", Role::Author);
    for (i, l) in [Lang::Zh, Lang::En, Lang::Zh].into_iter().enumerate() {
        let (want, not) = if l == Lang::Zh { (&node.zh, &node.en) } else { (&node.en, &node.zh) };
        assert!(holds(&seen[i], want) && !holds(&seen[i], not), "{i} {l:?}: the refused node's reason: {:?}", seen[i].drawn);
        let (want, not) = if l == Lang::Zh { (&rest.zh, &rest.en) } else { (&rest.en, &rest.zh) };
        assert!(holds(&seen[i], want) && !holds(&seen[i], not), "{i} {l:?}: the refused REST base's reason: {:?}", seen[i].drawn);
    }
}

#[test]
fn a_kit_pick_refused_says_why_in_the_language_switched_to() {
    if super::alone_in(module_path!(), "a_kit_pick_refused_says_why_in_the_language_switched_to") {
        return;
    }
    let s = recorded("kit");
    let why = both_of(|| app::kitx::Pick::parse("x", "").err().map(|f| f.human().to_string()).unwrap_or_default());
    assert!(!why.zh.is_empty() && why.zh != why.en, "the refusal speaks two languages: {why:?}");
    let (_, seen) = turned(s, "KitPickBad", Role::Author);
    for (i, l) in [Lang::Zh, Lang::En, Lang::Zh].into_iter().enumerate() {
        let (want, not) = if l == Lang::Zh { (&why.zh, &why.en) } else { (&why.en, &why.zh) };
        assert!(holds(&seen[i], want) && !holds(&seen[i], not), "{i} {l:?}: the pick's refusal: {:?}", seen[i].drawn);
    }
}

fn import_words(shell: &mut app::shell::Shell, words: &str, label: &str) -> String {
    let before: Vec<String> = app::register::read().ok().flatten().map(|r| r.rows.iter().map(|x| x.id.clone()).collect()).unwrap_or_default();
    let form = app::action::ImportForm::Words(words.to_string().into());
    let started = apply(shell, Action::ImportIdentity { form, seat: Role::Author, label: label.into(), network: app::deploy::CUSTOM.into() });
    assert!(!matches!(started, Applied::Trouble(_)), "{label}: {started:?}");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while shell.tasks.in_flight(app::task::Kind::Vault) && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    shell.drain();
    app::register::read().ok().flatten().and_then(|r| r.rows.iter().map(|x| x.id.clone()).find(|id| !before.contains(id))).unwrap_or_else(|| panic!("{label}: no row added"))
}

fn root(shell: &app::shell::Shell) -> std::path::PathBuf {
    shell.home.as_ref().map(|h| h.root().to_path_buf()).expect("a home open")
}

fn spoken(shell: &mut app::shell::Shell, lang: Lang) {
    answers!(apply_settled(shell, Action::SetLang { lang }), Applied::Spoken(_));
}

#[test]
fn the_window_speaks_the_language_of_the_home_it_moves_to_on_every_way_there() {
    if super::alone_in(module_path!(), "the_window_speaks_the_language_of_the_home_it_moves_to_on_every_way_there") {
        return;
    }
    super::vault_open();
    let ctx = egui::Context::default();
    let mut s = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    unwatched(&mut s);
    let a = import_words(&mut s, "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about", "a");
    let author = root(&s);
    spoken(&mut s, Lang::En);
    answers!(apply_settled(&mut s, Action::SwitchRole { to: Role::Grantee }), Applied::Seated(Role::Grantee));
    let grantee = root(&s);
    spoken(&mut s, Lang::Zh);
    let other = std::env::temp_dir().join(format!("zk-lang-turn-other-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&other);
    answers!(apply(&mut s, Action::ChangeHome { root: other.display().to_string() }), Applied::Homed { .. });
    spoken(&mut s, Lang::En);
    let other = root(&s);
    answers!(apply(&mut s, Action::ChangeHome { root: grantee.display().to_string() }), Applied::Homed { .. });
    let b = import_words(&mut s, "legal winner thank year wave sausage worth useful legal winner thank yellow", "b");
    let b_home = root(&s);
    spoken(&mut s, Lang::En);
    answers!(apply_settled(&mut s, Action::SwitchIdentity { id: a.clone() }), Applied::IdentitySwitched { .. });
    assert_eq!(root(&s), grantee, "a entered at the seat it was left in");
    let steps = vec![
        (Action::ChangeHome { root: other.display().to_string() }, other.clone(), Lang::En),
        (Action::ChangeHome { root: grantee.display().to_string() }, grantee.clone(), Lang::Zh),
        (Action::SwitchRole { to: Role::Author }, author.clone(), Lang::En),
        (Action::SwitchRole { to: Role::Grantee }, grantee.clone(), Lang::Zh),
        (Action::SwitchIdentity { id: b.clone() }, b_home.clone(), Lang::En),
        (Action::SwitchIdentity { id: a.clone() }, grantee.clone(), Lang::Zh),
    ];
    let got = app::window::probe_lang_turn(&ctx, s, Scene::Page(app::nav::Place::Home), steps.iter().map(|(a, _, _)| LangStep::Act(a.clone())).collect(), W, H);
    app::lang::set(Lang::Zh);
    let seen = got.1;
    assert_eq!((seen[0].home.as_ref(), seen[0].lang), (Some(&grantee), Some(Lang::Zh)), "opened in the grantee seat's home, in its language");
    let mut wrong = Vec::new();
    for (i, (a, home, lang)) in steps.iter().enumerate() {
        let f = &seen[i + 1];
        if f.home.as_ref() != Some(home) || f.lang != Some(*lang) {
            wrong.push(format!("{a:?}: in {:?} speaking {:?}; the home is {home:?}, set to {lang:?}", f.home, f.lang));
        }
    }
    assert!(wrong.is_empty(), "the window speaks the language of the home it moved to: {wrong:#?}");
}

#[test]
fn a_gas_balance_not_read_says_why_in_the_language_switched_to() {
    if super::alone_in(module_path!(), "a_gas_balance_not_read_says_why_in_the_language_switched_to") {
        return;
    }
    use zikaron_seal::ground::{Chain, Standing};
    zikaron_anchor::patience::set_waits(Some(std::time::Duration::ZERO));
    let mut s = recorded("gas");
    let payer = s.anchor.expect("a key that pays gas");
    s.commit_settings(|x| {
        super::write_on(x, 11_155_111, None);
        x.put_chain(Chain::new(777_777, Standing::Watch, [0x22; 20], 0));
    })
    .expect("a chain with no node");
    answers!(apply(&mut s, Action::ReadChainGas), Applied::Started(app::task::Kind::ChainGas));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while s.tasks.in_flight(app::task::Kind::ChainGas) && std::time::Instant::now() < until {
        s.drain();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    s.drain();
    assert!(matches!(s.chain_gas.of(777_777, &payer), Some(app::chainpages::Gas::Failed(_))), "the balance was not read: {:?}", s.chain_gas.of(777_777, &payer));
    let said = both_of(|| app::lang::fill1(Key::SetReadFailedNow, t(Key::FaultWhatNoEndpoint)));
    assert!(said.zh != said.en, "the sentence speaks two languages: {said:?}");
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let (_, seen) = app::window::probe_lang_turn(&ctx, s, Scene::Page(app::nav::Place::Settings(app::nav::Section::Network)), vec![LangStep::Lang(Lang::En), LangStep::Lang(Lang::Zh)], W, 4000.0);
    app::lang::set(Lang::Zh);
    for (i, l) in [Lang::Zh, Lang::En, Lang::Zh].into_iter().enumerate() {
        let (want, not) = if l == Lang::Zh { (&said.zh, &said.en) } else { (&said.en, &said.zh) };
        assert!(holds(&seen[i], want) && !holds(&seen[i], not), "{i} {l:?}: the balance not read says why: {:?}", seen[i].drawn);
    }
}
