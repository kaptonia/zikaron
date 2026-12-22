use super::vault_open;
use app::lang::{fill1, t, Key};
use app::window::NetPress;
use zikaron_ui::egui;

const W: f32 = 1180.0;
const H: f32 = 1600.0;
const ETHERSCAN: &str = "https://api.etherscan.io/v2/api";

fn shell_with_home(name: &str, chain: Option<u64>, nodes: &[&str]) -> (app::shell::Shell, std::path::PathBuf) {
    vault_open();
    let dir = std::env::temp_dir().join(format!("zk-net-page-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let ctx = egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let home = app::home::Home::open_or_create(&dir).expect("a home");
    shell.lock = Some(app::lock::take(&home).expect("the lock"));
    shell.home = Some(home);
    shell
        .commit_settings(|s| {
            super::chain_alone(s, chain);
            super::nodes_on(s, nodes.iter().map(|n| n.to_string()).collect());
        })
        .expect("the settings");
    shell.endpoints = app::chainx::nodes_of(&shell.settings);
    (shell, dir)
}

fn press(shell: app::shell::Shell, p: NetPress) -> (app::shell::Shell, Vec<String>) {
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let (shell, before, after) = app::window::probe_network_press(&ctx, shell, p, W, H);
    let new = after.into_iter().filter(|x| !before.contains(x)).collect();
    (shell, new)
}

#[test]
fn the_overviews_read_the_chain_key_reads_the_chain() {
    if super::alone_in(module_path!(), "the_overviews_read_the_chain_key_reads_the_chain") {
        return;
    }
    let (shell, dir) = shell_with_home("read-chain", Some(31337), &["31337=http://127.0.0.1:9"]);
    let faults = shell.faults.len();
    let (shell, _) = press(shell, NetPress::Key(t(Key::DoReadChain).to_string()));
    assert!(shell.faults.len() > faults || shell.tasks.in_flight(app::task::Kind::ChainReads) || shell.tasks.landings(app::task::Kind::ChainReads) > 0, "the press asked each chain's reading");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_rpc_card_adds_and_removes_one_node_a_row() {
    if super::alone_in(module_path!(), "the_rpc_card_adds_and_removes_one_node_a_row") {
        return;
    }
    let (shell, dir) = shell_with_home("rpc", Some(31337), &["31337=http://127.0.0.1:9"]);
    let (shell, _) = press(shell, NetPress::AddRpc("http://127.0.0.1:7".into()));
    assert_eq!(shell.settings.endpoints(), vec!["31337=http://127.0.0.1:9".to_string(), "31337=http://127.0.0.1:7".to_string()], "an address alone takes this home's chain");
    let (mut shell, drawn) = press(shell, NetPress::AddRpc("5=http://127.0.0.1:8".into()));
    assert_eq!(shell.settings.endpoints().len(), 2, "a node typed for another chain is not saved under this one");
    assert!(!drawn.is_empty(), "refused under the cell: {drawn:?}");
    for (typed, why) in [("31337=http://127.0.0.1:7", Key::NetRpcListed), ("http://127.0.0.1:7", Key::NetRpcListed), ("http://127.0.0.1:6 http://127.0.0.1:5", Key::NetRpcSpace)] {
        let before = shell.settings.endpoints().clone();
        let (back, drawn) = press(shell, NetPress::AddRpc(typed.into()));
        assert_eq!(back.settings.endpoints(), before, "{typed}: nothing saved");
        assert!(drawn.contains(&t(why).to_string()), "{typed}: refused under the cell: {drawn:?}");
        shell = back;
    }
    let (shell, _) = press(shell, NetPress::AtRowEnd("http://127.0.0.1:7".into()));
    assert_eq!(shell.settings.endpoints(), vec!["31337=http://127.0.0.1:9".to_string()], "that node alone is removed");
    drop(shell);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn with_no_chain_set_the_page_offers_only_to_add_a_network() {
    if super::alone_in(module_path!(), "with_no_chain_set_the_page_offers_only_to_add_a_network") {
        return;
    }
    let (shell, dir) = shell_with_home("nochain", None, &[]);
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let (shell, drawn, _) = app::window::probe_network_press(&ctx, shell, NetPress::Key(String::new()), W, H);
    assert!(drawn.contains(&t(Key::SetNetworkNone).to_string()) && drawn.contains(&t(Key::ChainAddNetwork).to_string()), "no chain said, and the one way on: {drawn:?}");
    assert!(!drawn.contains(&t(Key::NetRpcAdd).to_string()), "no chain's nodes to add to: {drawn:?}");
    assert!(shell.settings.endpoints().is_empty());
    drop(shell);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_rest_card_comes_with_its_switch_and_takes_one_service_once() {
    if super::alone_in(module_path!(), "the_rest_card_comes_with_its_switch_and_takes_one_service_once") {
        return;
    }
    let (shell, dir) = shell_with_home("rest", Some(1), &["1=https://rpc.example"]);
    assert!(!shell.settings.rest_on, "off by default");
    let (shell, drawn) = press(shell, NetPress::AtRowEnd(t(Key::NetRestMode).to_string()));
    assert!(shell.settings.rest_on);
    for k in [Key::NetRestTitle, Key::NetRestBase, Key::NetRestKey] {
        assert!(drawn.contains(&t(k).to_string()), "{:?} shows with the switch on: {drawn:?}", t(k));
    }
    let (shell, drawn) = press(shell, NetPress::AddRest(ETHERSCAN.into(), "ETHERSCAN-TEST-KEY-7f3a".into()));
    assert_eq!(shell.settings.rest_rows().into_iter().map(|(_, b)| b).collect::<Vec<_>>(), vec![ETHERSCAN.to_string()]);
    for w in [t(Key::NetSvcEtherscan).to_string(), fill1(Key::NetRestKeyTail, "7f3a")] {
        assert!(drawn.contains(&w), "{w}: {drawn:?}");
    }
    let (shell, drawn) = press(shell, NetPress::AddRest("https://API.etherscan.io/api".into(), "OTHER-KEY".into()));
    assert_eq!(shell.settings.rest_rows().into_iter().map(|(_, b)| b).collect::<Vec<_>>(), vec![ETHERSCAN.to_string()], "one service, one row");
    assert_eq!(app::machine::read().expect("machine").rest_keys.of("api.etherscan.io"), Some("ETHERSCAN-TEST-KEY-7f3a"), "the key kept is the first");
    assert!(drawn.contains(&t(Key::NetRestListed).to_string()), "refused under the cells: {drawn:?}");
    let mut shell = shell;
    shell.machine = app::machine::update(|m| m.rest_keys.0.clear()).expect("this machine's keys cleared");
    let (shell, drawn) = press(shell, NetPress::AddRest("https://api.etherscan.io/api".into(), "REFILLED-KEY-5e7d".into()));
    assert_eq!(shell.settings.rest_rows().into_iter().map(|(_, b)| b).collect::<Vec<_>>(), vec![ETHERSCAN.to_string()], "the row as it was");
    assert_eq!(shell.rest_key_tail(ETHERSCAN).as_deref(), Some("5e7d"), "its key here now");
    assert!(drawn.contains(&fill1(Key::NetRestKeyTail, "5e7d")), "{drawn:?}");
    let mut shell = shell;
    shell.machine = app::machine::update(|m| m.rest_keys.0.clear()).expect("cleared again");
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let (shell, drawn, _) = app::window::probe_network_press(&ctx, shell, NetPress::AtRowEnd(String::new()), W, H);
    assert!(drawn.contains(&t(Key::NetRestNoKey).to_string()), "a row with no key here says so: {drawn:?}");
    let (shell, _) = press(shell, NetPress::AddRest(ETHERSCAN.into(), "AGAIN-KEY-1a2b".into()));
    let (shell, _) = press(shell, NetPress::AtRowEnd(t(Key::NetRestMode).to_string()));
    assert!(!shell.settings.rest_on && shell.settings.rest_rows().into_iter().map(|(_, b)| b).collect::<Vec<_>>() == vec![ETHERSCAN.to_string()], "off keeps the row");
    let (shell, _) = press(shell, NetPress::AtRowEnd(t(Key::NetRestMode).to_string()));
    let (shell, _) = press(shell, NetPress::AtRowEnd(ETHERSCAN.into()));
    assert!(shell.settings.rest_rows().is_empty(), "removed");
    assert!(app::machine::read().expect("machine").rest_keys.of("api.etherscan.io").is_none(), "with this machine's key");
    drop(shell);
    let _ = std::fs::remove_dir_all(&dir);
}

fn dead() -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", l.local_addr().expect("addr"));
    drop(l);
    url
}

fn other_chain() -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", l.local_addr().expect("addr"));
    std::thread::spawn(move || {
        use std::io::{Read, Write};
        for s in l.incoming().flatten() {
            let mut s = s;
            let mut b = [0u8; 4096];
            let _ = s.read(&mut b);
            let body = "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":\"0x5\"}";
            let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
        }
    });
    url
}

fn read_failed(name: &str, nodes: &[String]) -> (app::shell::Shell, std::path::PathBuf) {
    let specs: Vec<String> = nodes.iter().map(|n| format!("31337={n}")).collect();
    let (mut shell, dir) = shell_with_home(name, Some(31337), &specs.iter().map(String::as_str).collect::<Vec<_>>());
    shell.anchor = Some(app::key::Address([0x15; 20]));
    app::chainx::forget_serving();
    assert!(matches!(app::action::apply(&mut shell, app::action::Action::ReadChain), app::action::Applied::Started(app::task::Kind::Chain)));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !shell.drain().iter().any(|o| o.kind == app::task::Kind::Chain) {
        assert!(std::time::Instant::now() < until, "the read landed");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(shell.chain_reading().is_err(), "the read failed");
    (shell, dir)
}

#[test]
fn a_failed_read_names_each_node_with_its_words_however_many() {
    if super::alone_in(module_path!(), "a_failed_read_names_each_node_with_its_words_however_many") {
        return;
    }
    let gone = dead();
    let (shell, dir) = read_failed("one", std::slice::from_ref(&gone));
    let each: Vec<String> = shell.chain_reading().err().map(|f| f.each().into_iter().map(str::to_string).collect()).unwrap_or_default();
    assert_eq!(each.len(), 1, "{each:?}");
    assert!(each[0].contains(&zikaron_net::sayable(&gone)), "the one node, by name: {each:?}");
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let (shell, drawn, _) = app::window::probe_network_press(&ctx, shell, NetPress::AtRowEnd(String::new()), W, H);
    assert!(drawn.contains(&t(Key::SetWhatEachSaid).to_string()), "what each said, on the page: {drawn:?}");
    drop(shell);
    let _ = std::fs::remove_dir_all(&dir);
    let (other, gone) = (other_chain(), dead());
    let (shell, dir) = read_failed("two", &[other.clone(), gone.clone()]);
    let each: Vec<String> = shell.chain_reading().err().map(|f| f.each().into_iter().map(str::to_string).collect()).unwrap_or_default();
    assert_eq!(each.len(), 2, "{each:?}");
    assert!(each.iter().any(|l| l.contains(&zikaron_net::sayable(&other)) && l.contains('5')), "another chain's node, as such: {each:?}");
    assert!(each.iter().any(|l| l.contains(&zikaron_net::sayable(&gone))), "the dead one: {each:?}");
    drop(shell);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_cap_on_questions_per_node_is_one_row_taking_one_to_a_thousand_and_kept_with_the_nodes() {
    use app::action::{apply, Action, Applied};
    let (mut shell, dir) = shell_with_home("log-asks", Some(31337), &["31337=http://127.0.0.1:9"]);
    for n in [0u64, 1001] {
        assert!(matches!(apply(&mut shell, Action::SetLogAsks { n }), Applied::Trouble(_)), "{n} is refused");
    }
    let home = app::home::Home::open_or_create(&dir).expect("the home");
    assert_eq!(app::settings::Settings::read(&home).expect("read").log_asks, None, "nothing outside the bounds is kept");
    assert_eq!(shell.settings.log_asks(), zikaron_anchor::action::ASKS_DEFAULT, "the default until one is set");
    for n in [1u64, 1000, 7] {
        assert!(matches!(apply(&mut shell, Action::SetLogAsks { n }), Applied::LogAsks(m) if m == n), "{n} is taken");
    }
    let kept = app::settings::Settings::read(&home).expect("read");
    assert_eq!((kept.log_asks, kept.endpoints()), (Some(7), vec!["31337=http://127.0.0.1:9".to_string()]), "kept in the settings beside the nodes");
    assert_eq!(kept.ground().log_asks, Some(7), "the command line's reading of the home sees the same number");
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let (_shell, drawn, _) = app::window::probe_network_press(&ctx, shell, NetPress::Key(String::new()), W, H);
    for words in [t(Key::SetLogAsks), t(Key::DoSetLogAsks), "7"] {
        assert!(drawn.iter().any(|d| d == words), "the page draws {words}: {drawn:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

fn top_and_heads(shell: app::shell::Shell) -> (app::shell::Shell, Vec<String>) {
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let (shell, drawn, _) = app::window::probe_network_press(&ctx, shell, NetPress::Key(String::new()), W, H);
    (shell, drawn)
}

#[test]
fn the_top_card_says_one_chain_online_or_not_all_online_from_two_and_not_read_before_any_reading() {
    if super::alone_in(module_path!(), "the_top_card_says_one_chain_online_or_not_all_online_from_two_and_not_read_before_any_reading") {
        return;
    }
    let each = |c: app::chainx::Checked| -> app::own::Verdicts { app::own::Contract::ALL.iter().map(|k| (*k, c.clone())).collect() };
    let (mut shell, dir) = shell_with_home("top-card", Some(31337), &["31337=http://127.0.0.1:9"]);
    let numbered = app::lang::fill1(Key::ChainNumbered, "31337");
    let (back, drawn) = top_and_heads(shell);
    shell = back;
    assert!(drawn.contains(&format!("{} \u{b7} {}", t(Key::ChainOne), t(Key::SetNotRead))), "before any reading: not read, not zero online: {drawn:?}");
    assert_eq!(drawn.iter().filter(|x| x.contains(&numbered)).count(), 1, "a chain with no name says its number once: {drawn:?}");
    for (reading, said) in [(app::chainx::Checked::Pass(2), t(Key::ChainOneUp)), (app::chainx::Checked::Down(Vec::new()), t(Key::ChainOneDown))] {
        shell.chain_reads = vec![(31337, each(reading))];
        let (back, drawn) = top_and_heads(shell);
        shell = back;
        assert!(drawn.iter().any(|x| x == said), "one chain: {said}: {drawn:?}");
    }
    shell.commit_settings(|s| s.put_chain(zikaron_seal::ground::Chain::new(10, zikaron_seal::ground::Standing::Watch, [0x22; 20], 0))).expect("a second chain");
    shell.chain_reads = vec![(31337, each(app::chainx::Checked::Pass(2)))];
    let (back, drawn) = top_and_heads(shell);
    shell = back;
    assert!(drawn.contains(&app::lang::fill2(Key::ChainsOnlineSome, "2", "1")), "one of two read and up: {drawn:?}");
    shell.chain_reads = vec![(10, each(app::chainx::Checked::Pass(2))), (31337, each(app::chainx::Checked::Pass(2)))];
    let (shell, drawn) = top_and_heads(shell);
    assert!(drawn.contains(&app::lang::fill1(Key::ChainsOnlineAll, "2")), "two and both up: {drawn:?}");
    let named = app::readnets::called(10, None).whole();
    assert_eq!(named, format!("{} \u{b7} {}", app::readnets::chain_name(10, None), app::lang::fill1(Key::ChainNumbered, "10")), "a named chain: name, then number");
    assert_eq!(app::readnets::called(31337, None).whole(), numbered, "no name: the number alone");
    drop(shell);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_gas_balance_is_read_again_after_each_task_that_changes_the_chain_and_not_after_a_read_of_another() {
    if super::alone_in(module_path!(), "the_gas_balance_is_read_again_after_each_task_that_changes_the_chain_and_not_after_a_read_of_another") {
        return;
    }
    let landed_once = |name: &str, kind: app::task::Kind| -> (u64, bool) {
        let (mut shell, dir) = shell_with_home(name, Some(31337), &["31337=http://127.0.0.1:9"]);
        shell.anchor = Some(app::key::Address([0x15; 20]));
        let _ = shell.tasks.spawn(kind, || Err(app::fault::Fault::known(app::fault::Known::Unreachable, String::new())));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while shell.tasks.in_flight(kind) && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let ctx = egui::Context::default();
        let _ = zikaron_ui::skin::dress(&ctx);
        let (shell, _) = app::window::probe_frames(&ctx, shell, app::nav::Place::Settings(app::nav::Section::Keys), None, 1180.0, 760.0, 4);
        let read = shell.tasks.in_flight(app::task::Kind::Chain) || shell.tasks.landings(app::task::Kind::Chain) > 0;
        let _ = std::fs::remove_dir_all(&dir);
        (shell.tasks.landings(kind), read)
    };
    for kind in [app::task::Kind::Anchor, app::task::Kind::Rotate, app::task::Kind::RerootFee] {
        let (landed, read) = landed_once(&format!("gas-{}", kind.as_str()), kind);
        assert!(landed > 0 && read, "{kind:?} landed and the balance was read again");
    }
    let (landed, read) = landed_once("gas-verify", app::task::Kind::Verify);
    assert!(landed > 0 && !read, "a read of someone's package leaves the balance alone");
}

#[test]
fn the_add_network_form_has_no_rest_cell_and_adds_no_rest_row() {
    if super::alone_in(module_path!(), "the_add_network_form_has_no_rest_cell_and_adds_no_rest_row") {
        return;
    }
    let (shell, dir) = shell_with_home("add-no-rest", Some(31337), &["31337=http://127.0.0.1:9"]);
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let place = app::nav::Place::Settings(app::nav::Section::Network);
    let steps = [app::window::Walk::Land(app::task::Kind::Chain), app::window::Walk::Press(t(Key::ChainAddNetwork).to_string()), app::window::Walk::Press(t(Key::U3Custom).to_string())];
    let (_, said) = app::window::probe_walk(&ctx, shell, place, None, &steps, 1180.0, 760.0);
    let rest = |texts: &Vec<String>| texts.iter().filter(|x| *x == t(Key::NetRestTitle)).count();
    assert!(said.len() == 3 && said[2].iter().any(|x| x == t(Key::BasisFrom)), "the form is up: {:?}", said.get(2));
    assert_eq!(rest(&said[2]), rest(&said[0]), "the form draws no REST cell of its own");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_add_network_card_offers_the_presets_of_the_table_and_in_test_mode_only_a_chain_of_ones_own() {
    if super::alone_in(module_path!(), "the_add_network_card_offers_the_presets_of_the_table_and_in_test_mode_only_a_chain_of_ones_own") {
        return;
    }
    let presets: Vec<&str> = app::deploy::of_kind(app::deploy::Kind::Preset).map(|d| t(d.label)).collect();
    assert_eq!(presets, [t(Key::ChainOpMainnet), t(Key::ChainBase)], "the presets are OP Mainnet and Base, from the table");
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let place = app::nav::Place::Settings(app::nav::Section::Network);
    let steps = [app::window::Walk::Land(app::task::Kind::Chain), app::window::Walk::Press(t(Key::ChainAddNetwork).to_string())];
    for test in [false, true] {
        let (mut shell, dir) = shell_with_home(if test { "add-test" } else { "add-main" }, Some(31337), &["31337=http://127.0.0.1:9"]);
        if test {
            shell.commit_settings(|s| s.testing = true).expect("a test home");
        }
        let (_, said) = app::window::probe_walk(&ctx, shell, place.clone(), None, &steps, 1180.0, 760.0);
        assert!(said.len() == 2 && said[0].iter().any(|x| x == t(Key::ChainAddNetwork)), "test {test}: the add row is there; victim: a tester with no way to watch a chain of their own: {:?}", said.first());
        let shown: Vec<&str> = presets.iter().copied().filter(|p| said[1].iter().any(|x| x == p)).collect();
        assert!(said[1].iter().any(|x| x == t(Key::BasisFrom)) && (test || said[1].iter().any(|x| x == t(Key::U3Custom))), "test {test}: a chain of one's own offered: {:?}", said[1]);
        assert_eq!(shown, if test { Vec::new() } else { presets.clone() }, "test {test}: the presets of the main mode, and none in test mode");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
