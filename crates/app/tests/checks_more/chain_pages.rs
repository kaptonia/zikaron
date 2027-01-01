use app::chainpages as cp;

fn home_of(registry: &str, id: &str) -> Vec<String> {
    let at = registry.find(&format!("\"id\": \"{id}\"")).unwrap_or_else(|| panic!("the {id} component"));
    let home = &registry[at..];
    let home = &home[home.find("\"home\"").expect("its home")..];
    let home = &home[..home.find(']').expect("its home's end")];
    home.split('"').filter(|x| x.ends_with(".rs") && x.contains("/src/")).map(str::to_string).collect()
}

#[test]
fn the_chain_pages_files_carry_no_content_of_this_product() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let registry = std::fs::read_to_string(root.join("family-components.json")).expect("the component registry");
    let files = home_of(&registry, "chain-pages");
    for f in ["crates/app/src/chainpages.rs", "crates/app/src/window/chainpages.rs", "crates/zikaron-send/src/fingerprint.rs"] {
        assert!(files.iter().any(|x| x == f), "{f} is in the piece's home: {files:?}");
    }
    const NAMES: [&str; 14] = ["ground::Chain", "Standing", "own::Contract", "Contract::", "Known::", "Action::", "deploy::", "readnets::", "zikaron/2", "Sepolia", "sepolia", "Optimism", "op-mainnet", "Ethereum"];
    for f in &files {
        let code = super::code_only(&std::fs::read_to_string(root.join(f)).unwrap_or_else(|_| panic!("{f} reads")));
        for name in NAMES {
            assert!(!code.contains(name), "{f} names `{name}`");
        }
    }
}

#[test]
fn a_judgement_stands_only_over_the_very_cells_it_judged() {
    let cells = cp::blank(&["0xaa".to_string(), "0xbb".to_string()]);
    assert_eq!(cells.len(), cp::CONTRACTS + 2, "the fixed cells and one per contract");
    let j = cp::Judged { cells: cells.clone(), each: vec![true, false] };
    assert!(j.stands(&cells), "the same cells");
    for i in 0..cells.len() {
        let mut edited = cells.clone();
        edited[i].push('1');
        assert!(!j.stands(&edited), "cell {i} edited: the judgement no longer stands");
    }
}

#[test]
fn each_check_runs_once_in_order_and_the_failed_make_one_sentence() {
    let mut ran = Vec::new();
    let got = cp::each(&[3u8, 1, 2], |k| {
        ran.push(k);
        k * 10
    });
    assert_eq!(ran, vec![3, 1, 2], "each in the order given, once");
    assert_eq!(got, vec![(3, 30), (1, 10), (2, 20)]);
    assert_eq!(cp::said(&[]), None, "nothing failed, nothing said");
    assert_eq!(cp::said(&[("A".into(), "x".into()), ("C".into(), "z".into())]).as_deref(), Some("A: x \u{b7} C: z"), "one sentence, each failed one by name");
    assert!(!cp::may_next(true, false), "a failure over these cells holds the next step");
    assert!(!cp::may_next(false, true), "a check under way holds it");
    assert!(cp::may_next(false, false));
}

#[test]
fn the_count_online_takes_only_chains_read_and_up() {
    let read = |c: u64| match c {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    };
    let o = cp::Online::of(&[1, 2, 3], read);
    assert_eq!((o.chains, o.read, o.up, o.all()), (3, 2, 1, false), "a chain not read is neither read nor counted up");
    assert_eq!(cp::Online::of(&[3], read).read, 0, "nothing read yet");
    assert!(cp::Online::of(&[1], read).all());
    assert!(!cp::Online::of(&[], read).all(), "no chain is not all online");
    assert_eq!(cp::order(vec![(7, 2u8), (5, 0), (6, 1), (8, 2)], |c| c.1), vec![(5, 0), (6, 1), (7, 2), (8, 2)], "ranked, and kept in their order within a rank");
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
fn each_chain_shows_its_own_gas_and_the_writing_chain_the_reading_the_sync_shows() {
    if super::alone_in(module_path!(), "each_chain_shows_its_own_gas_and_the_writing_chain_the_reading_the_sync_shows") {
        return;
    }
    use zikaron_seal::ground::{Chain, Standing};
    let (mut s, _) = author("gas");
    super::write_on(&mut s.settings, 11_155_111, app::key::Address::parse("0xc29410b882c4c3b77e33659d2f06ac563e7b08a3"));
    s.settings.put_chain(Chain::new(10, Standing::Watch, [0x11; 20], 0));
    s.settings.put_chain(Chain::new(777_777, Standing::Watch, [0x22; 20], 0));
    s.settings.put_chain(Chain::new(8453, Standing::Watch, [0x33; 20], 0));
    let who = s.anchor.expect("a signing key");
    s.chain = Some(app::task::Done::Chain { gas_wei: Some(250_000_000_000_000_000), sources: 2, single_source: false, unanswered: Vec::new(), differed: Vec::new(), head_time: None });
    s.chain_gas.landed(app::key::Address([0x99; 20]), 8453, app::chainpages::Gas::Held(7));
    s.chain_gas.landed(who, 10, app::chainpages::Gas::Held(0));
    s.chain_gas.landed(who, 777_777, app::chainpages::Gas::Held(1_500_000_000_000_000_000));
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let place = app::nav::Place::Settings(app::nav::Section::Network);
    let (s, g) = app::window::probe_geometry(&ctx, s, app::window::Scene::Page(place), 1180.0, 4000.0);
    let texts: Vec<&str> = g.texts.iter().map(|(x, _)| x.as_str()).collect();
    assert_eq!(texts.iter().filter(|x| **x == app::lang::t(app::lang::Key::IdGas)).count(), 4, "one gas row on each chain: {texts:?}");
    assert!(texts.contains(&"0.2500 ETH"), "the writing chain shows the reading the sync shows: {texts:?}");
    assert!(texts.contains(&"0 ETH"), "a preset chain with none says 0 in ETH: {texts:?}");
    assert!(texts.contains(&"1.5000"), "a chain added by hand: the bare number");
    assert!(texts.contains(&app::lang::t(app::lang::Key::SetNotRead)), "a reading for another key is not this key's");
    let mut s = s;
    s.chain_gas.landed(who, 8453, app::chainpages::Gas::Failed("refused".into()));
    let (s, g) = app::window::probe_geometry(&ctx, s, app::window::Scene::Page(place), 1180.0, 4000.0);
    assert!(g.texts.iter().any(|(x, _)| *x == app::lang::fill1(app::lang::Key::SetReadFailedNow, "refused")), "a read that failed says why");
    let mut s = s;
    s.anchor = None;
    let (_, g) = app::window::probe_geometry(&ctx, s, app::window::Scene::Page(place), 1180.0, 4000.0);
    assert!(!g.texts.iter().any(|(x, _)| x == app::lang::t(app::lang::Key::IdGas)), "no key to pay gas: no gas row");
}

#[test]
fn a_fee_is_said_in_eth_only_on_a_chain_whose_coin_is_eth() {
    if super::alone_in(module_path!(), "a_fee_is_said_in_eth_only_on_a_chain_whose_coin_is_eth") {
        return;
    }
    use app::window::{Scene, SheetScene};
    assert!(app::lang::TABLE.iter().all(|(_, zh, en)| !zh.contains("ETH") && !en.contains("ETH")), "no sentence carries a coin's name: the unit comes from the chain");
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let log = app::nav::Place::View(app::nav::View::Log, 0);
    for (chain, eth) in [(777_777u64, false), (11_155_111, true)] {
        let (mut s, _) = author(&format!("fee-{chain}"));
        super::write_on(&mut s.settings, chain, app::key::Address::parse("0xc29410b882c4c3b77e33659d2f06ac563e7b08a3"));
        for scene in [SheetScene::Send, SheetScene::Upgrade] {
            let (back, g) = app::window::probe_geometry(&ctx, s, Scene::Sheet(log, scene), 1180.0, 1600.0);
            s = back;
            let texts: Vec<&str> = g.texts.iter().map(|(x, _)| x.as_str()).collect();
            let said: Vec<&str> = texts.iter().copied().filter(|x| x.contains("ETH")).collect();
            assert_eq!(!said.is_empty(), eth, "chain {chain}, {scene:?}: a fee in ETH only where the chain's coin is ETH: {texts:?}");
        }
    }
}

#[test]
fn a_shortfall_names_a_coin_only_when_every_chain_it_could_be_on_has_that_coin() {
    if super::alone_in(module_path!(), "a_shortfall_names_a_coin_only_when_every_chain_it_could_be_on_has_that_coin") {
        return;
    }
    use zikaron_seal::ground::{Chain, Standing};
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let short = || app::fault::Fault::known(app::fault::Known::InsufficientFunds, app::action::funds_tail(2_000_000_000_000_000, 1_000_000_000_000_000));
    for (earlier, eth) in [(777_777u64, false), (10, true)] {
        let (mut s, _) = author(&format!("short-{earlier}"));
        super::write_on(&mut s.settings, 11_155_111, app::key::Address::parse("0xc29410b882c4c3b77e33659d2f06ac563e7b08a3"));
        s.settings.put_chain(Chain::new(earlier, Standing::Earlier, [0x22; 20], 0));
        let (_, said) = app::window::probe_fault_toast(&ctx, s, short(), 900.0, 700.0);
        let (_, next, _) = said.expect("the shortfall is told");
        assert!(next.contains("0.0020") && next.contains("0.0010"), "both amounts: {next}");
        assert_eq!(next.contains("ETH"), eth, "earlier chain {earlier}: the coin named only when every basis chain's coin is ETH: {next}");
    }
}

#[test]
fn a_chain_with_only_rest_rows_is_read_for_gas_through_the_table_its_contracts_are_read_through() {
    if super::alone_in(module_path!(), "a_chain_with_only_rest_rows_is_read_for_gas_through_the_table_its_contracts_are_read_through") {
        return;
    }
    use zikaron_seal::ground::{Chain, Standing};
    zikaron_anchor::patience::set_waits(Some(std::time::Duration::ZERO));
    let (mut s, _) = author("rest-gas");
    super::write_on(&mut s.settings, 11_155_111, app::key::Address::parse("0xc29410b882c4c3b77e33659d2f06ac563e7b08a3"));
    s.settings.put_chain(Chain::new(777_777, Standing::Watch, [0x22; 20], 0));
    let added = app::action::apply(&mut s, app::action::Action::AddRest { chain: "777777".into(), base: "https://127.0.0.1:1/v2/api".into(), key: app::secret::Secret::of("rest-gas-key") });
    assert!(matches!(added, app::action::Applied::RestAdded { .. }), "{added:?}");
    let no_nodes = app::lang::t(app::lang::Key::FaultWhatNoEndpoint).to_string();
    for on in [true, false] {
        s.commit_settings(|x| x.rest_on = on).expect("the REST switch");
        let _ = s.drain();
        assert!(matches!(app::action::apply(&mut s, app::action::Action::ReadChainGas), app::action::Applied::Started(app::task::Kind::ChainGas)));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while s.tasks.in_flight(app::task::Kind::ChainGas) && std::time::Instant::now() < deadline {
            let _ = s.drain();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let _ = s.drain();
        let got = s.chain_gas.each.iter().find(|(c, _)| *c == 777_777).map(|(_, g)| g.clone());
        let Some(app::chainpages::Gas::Failed(why)) = got else { panic!("REST {on}: the row says it was not read: {got:?}") };
        assert_eq!(why.spoken() == no_nodes, !on, "REST {on}: nodes unset is said only when the chain has no node in the table its contracts are read through: {why:?}");
    }
}

#[test]
fn a_fee_is_said_in_the_coin_of_the_chain_it_is_paid_on() {
    if super::alone_in(module_path!(), "a_fee_is_said_in_the_coin_of_the_chain_it_is_paid_on") {
        return;
    }
    use app::window::{Scene, SheetScene};
    use zikaron_seal::ground::{Chain, Standing};
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let log = app::nav::Place::View(app::nav::View::Log, 0);
    for (write, earlier) in [(11_155_111u64, 777_777u64), (777_777, 11_155_111)] {
        let (mut s, _) = author(&format!("lane-{write}"));
        super::write_on(&mut s.settings, write, app::key::Address::parse("0xc29410b882c4c3b77e33659d2f06ac563e7b08a3"));
        s.settings.put_chain(Chain::new(earlier, Standing::Earlier, [0x22; 20], 0));
        for lane in [write, earlier] {
            s.gas_lane = Some((lane, Vec::new()));
            let (back, g) = app::window::probe_geometry(&ctx, s, Scene::Sheet(log, SheetScene::Send), 1180.0, 1600.0);
            s = back;
            let texts: Vec<&str> = g.texts.iter().map(|(x, _)| x.as_str()).collect();
            let eth = texts.iter().any(|x| x.contains("ETH"));
            assert_eq!(eth, lane == 11_155_111, "writing {write}, a batch on {lane}: the cap in that chain's coin: {texts:?}");
            assert!(texts.iter().any(|x| x.starts_with("0.")), "the cap is said: {texts:?}");
        }
        let (_, g) = app::window::probe_geometry(&ctx, s, Scene::Sheet(log, SheetScene::Upgrade), 1180.0, 1600.0);
        let texts: Vec<&str> = g.texts.iter().map(|(x, _)| x.as_str()).collect();
        assert!(!texts.iter().any(|x| x.contains("ETH")), "writing {write}, earlier {earlier}: an upgrade summed over chains of two coins names none: {texts:?}");
    }
}

fn gas_author(tag: &str) -> (app::shell::Shell, app::key::Address) {
    use zikaron_seal::ground::{Chain, Standing};
    let (mut s, _) = author(tag);
    super::write_on(&mut s.settings, 11_155_111, app::key::Address::parse("0xc29410b882c4c3b77e33659d2f06ac563e7b08a3"));
    s.settings.put_chain(Chain::new(10, Standing::Watch, [0x11; 20], 0));
    s.settings.put_chain(Chain::new(777_777, Standing::Watch, [0x22; 20], 0));
    let who = s.anchor.expect("a signing key");
    s.chain_gas.landed(who, 10, app::chainpages::Gas::Held(5));
    s.chain_gas.landed(who, 777_777, app::chainpages::Gas::Held(9));
    (s, who)
}

fn fee_paid_on(chain: u64) -> app::task::Done {
    app::task::Done::RerootFee(app::action::FeeReading { chain, to: app::key::Address([0x44; 20]), has: 1, need: 1, give: 1, office_has: 1, cost: 1, sent: Some(format!("0x{}", "ab".repeat(32))) })
}

fn finished(s: &app::shell::Shell, kind: app::task::Kind) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !s.tasks.finished_in_flight(kind) && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

#[test]
fn a_transaction_landed_on_a_chain_voids_that_chains_gas_reading_and_no_other() {
    if super::alone_in(module_path!(), "a_transaction_landed_on_a_chain_voids_that_chains_gas_reading_and_no_other") {
        return;
    }
    let (mut s, who) = gas_author("void");
    assert_eq!(s.tasks.spawn(app::task::Kind::RerootFee, || Ok(fee_paid_on(10))), app::task::Spawned::Started);
    finished(&s, app::task::Kind::RerootFee);
    let _ = s.drain();
    assert_eq!(s.chain_gas.of(10, &who), None, "the chain the fee was paid on has no reading");
    assert_eq!(s.chain_gas.of(777_777, &who), Some(&app::chainpages::Gas::Held(9)), "another chain keeps its reading");
}

#[test]
fn the_window_reads_gas_again_once_a_transaction_lands_on_another_chain() {
    if super::alone_in(module_path!(), "the_window_reads_gas_again_once_a_transaction_lands_on_another_chain") {
        return;
    }
    let (mut s, _) = gas_author("reread");
    assert_eq!(s.tasks.spawn(app::task::Kind::RerootFee, || Ok(fee_paid_on(10))), app::task::Spawned::Started);
    finished(&s, app::task::Kind::RerootFee);
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let (s, _) = app::window::probe_frames(&ctx, s, app::nav::Place::Settings(app::nav::Section::Network), None, 1180.0, 1600.0, 3);
    assert_eq!(s.tasks.starts(app::task::Kind::ChainGas), 1, "one read of each chain's gas, started on the landing");
}

#[test]
fn the_balances_a_key_change_reads_after_it_lands_are_that_keys_gas_readings() {
    if super::alone_in(module_path!(), "the_balances_a_key_change_reads_after_it_lands_are_that_keys_gas_readings") {
        return;
    }
    let (mut s, who) = gas_author("fresh");
    let rotation = |fresh: Vec<(u64, u128)>, went_on: Option<u64>, fund: app::key::Address| app::task::Done::Rotation { chains: Vec::new(), said: None, unread: None, left: None, settled: Vec::new(), gone: false, reverted: None, fresh, withdrawn: false, went_on, fund: Some(fund) };
    let done = rotation(vec![(10, 42), (777_777, 43)], Some(10), who);
    assert_eq!(s.tasks.spawn(app::task::Kind::Rotate, move || Ok(done)), app::task::Spawned::Started);
    finished(&s, app::task::Kind::Rotate);
    let _ = s.drain();
    assert_eq!(s.chain_gas.of(10, &who), Some(&app::chainpages::Gas::Held(42)), "read after the landing, for the key that pays");
    assert_eq!(s.chain_gas.of(777_777, &who), Some(&app::chainpages::Gas::Held(43)));
    let other = rotation(vec![(777_777, 1)], None, app::key::Address([0x77; 20]));
    assert_eq!(s.tasks.spawn(app::task::Kind::Rotate, move || Ok(other)), app::task::Spawned::Started);
    finished(&s, app::task::Kind::Rotate);
    let _ = s.drain();
    assert_eq!(s.chain_gas.of(777_777, &who), Some(&app::chainpages::Gas::Held(43)), "another key's balances are not this key's gas");
}

#[test]
fn a_gas_read_begun_before_a_chain_was_voided_does_not_write_that_chain_back() {
    let who = app::key::Address([0x99; 20]);
    let mut g = app::chainpages::GasReads::default();
    let before = g.begin();
    g.void(10);
    g.landed_in(who, 10, app::chainpages::Gas::Held(1), before);
    g.landed_in(who, 777_777, app::chainpages::Gas::Held(2), before);
    assert_eq!(g.of(10, &who), None, "begun before the void: not written back");
    assert_eq!(g.of(777_777, &who), Some(&app::chainpages::Gas::Held(2)), "another chain's cell from the same read lands");
    assert!(g.owed_since(before, None), "that read owes another");
    assert!(!g.owed_since(before, Some(10)), "a void of the writing chain owes no gas read");
    let after = g.begin();
    assert!(!g.owed_since(after, None), "a read begun after the void owes none");
    g.landed_in(who, 10, app::chainpages::Gas::Held(3), after);
    assert_eq!(g.of(10, &who), Some(&app::chainpages::Gas::Held(3)), "begun after the void: lands");
    g.clear();
    assert_eq!(g.begin(), after + 1, "the turns keep counting across a clear");
}

#[test]
fn the_writing_chain_is_read_again_once_a_withdrawal_notice_lands_on_it() {
    if super::alone_in(module_path!(), "the_writing_chain_is_read_again_once_a_withdrawal_notice_lands_on_it") {
        return;
    }
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let mut started = Vec::new();
    for chain in [11_155_111u64, 10] {
        let (mut s, _) = gas_author(&format!("withdrew-{chain}"));
        s.endpoints = vec![app::chainx::Endpoint::at(11_155_111, "http://127.0.0.1:1")];
        let done = app::task::Done::Withdrew {
            root: None,
            entry: format!("0x{}", "aa".repeat(32)),
            grant: format!("0x{}", "bb".repeat(32)),
            chain,
            noticed: zikaron_send::withdraw::Noticed { fell: zikaron_send::one::Fell { tx: format!("0x{}", "cc".repeat(32)), block: 9, status: 1, gas_used: Some(21_000) }, back: zikaron_send::withdraw::Back::Counted },
        };
        assert_eq!(s.tasks.spawn(app::task::Kind::Gate, move || Ok(done)), app::task::Spawned::Started);
        finished(&s, app::task::Kind::Gate);
        let (s, _) = app::window::probe_frames(&ctx, s, app::nav::Place::Settings(app::nav::Section::Network), None, 1180.0, 1600.0, 3);
        started.push((s.tasks.starts(app::task::Kind::Chain), s.tasks.starts(app::task::Kind::ChainGas)));
    }
    assert_eq!(started, vec![(1, 0), (0, 1)], "landed on the writing chain: its reading again; on another chain: each chain's gas");
}

#[test]
fn installing_a_package_changed_since_it_was_checked_says_so_deletes_it_and_opens_nothing() {
    if super::alone_in(module_path!(), "installing_a_package_changed_since_it_was_checked_says_so_deletes_it_and_opens_nothing") {
        return;
    }
    use app::lang::{fill1, t, Key};
    let (mut s, at) = author("open-changed");
    for (form, swap) in [("changed", true), ("gone", false)] {
        let dir = at.join(format!("update-{form}"));
        std::fs::create_dir_all(&dir).expect("a folder");
        let path = dir.join("p.dmg");
        std::fs::write(&path, b"package").expect("package");
        let digest = app::update::digest_of_file(&path).expect("digest");
        if swap {
            std::fs::write(&path, b"packagf").expect("changed");
        } else {
            std::fs::remove_file(&path).expect("gone");
        }
        s.update.phase = app::update::Phase::Ready(app::update::Ready { version: (0, 2, 3, 0), path: path.clone(), digest, block: 12 });
        let ctx = zikaron_ui::egui::Context::default();
        let _ = zikaron_ui::skin::dress(&ctx);
        let (back, said) = app::window::probe_update_open(&ctx, s, 900.0, 700.0);
        s = back;
        assert_eq!(said, Some((fill1(Key::UpdateSumsFailed, "0.2.3"), t(Key::UpdateDeletedSmall).to_string())), "{form}: the press is answered by name");
        assert!(!path.exists(), "{form}: no package is left to open");
        assert_eq!(s.update.phase, app::update::Phase::Unknown, "{form}: the row asks for a check again");
    }
}

#[test]
fn a_press_on_next_brings_the_first_cell_left_empty_into_sight_on_the_sheet_and_in_the_wizard() {
    if super::alone_in(module_path!(), "a_press_on_next_brings_the_first_cell_left_empty_into_sight_on_the_sheet_and_in_the_wizard") {
        return;
    }
    use app::lang::{t, Key};
    use app::window::Walk;
    let (mut s, _) = author("seek");
    let press = |k: Key| Walk::Press(t(k).to_string());
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let net = app::nav::Place::Settings(app::nav::Section::Network);
    for (at, wizard, steps) in [
        (net, None, [press(Key::ChainAddNetwork), press(Key::U3Custom), Walk::Wheel(-4000.0), press(Key::WizardNext)]),
        (app::nav::Place::Home, Some(app::nav::Step::Network), [press(Key::U3Custom), press(Key::WizardNext), Walk::Wheel(-4000.0), press(Key::WizardNext)]),
    ] {
        let (back, said) = app::window::probe_walk_sight(&ctx, s, at, wizard, &steps, 1100.0, 460.0);
        s = back;
        let first = |i: usize| said[i].iter().any(|x| x == t(Key::BasisChain));
        assert!(first(1) && !first(2), "{wizard:?}: scrolled past the first row: {:?} THEN {:?}", said[1], said[2]);
        assert!(first(3), "{wizard:?}: victim: one who presses Next at the foot of the page and sees nothing happen, the empty cell being above: {:?}", said[3]);
    }
}

#[test]
fn a_log_index_not_in_use_says_whether_the_chain_has_no_node_or_only_nodes_at_home() {
    if super::alone_in(module_path!(), "a_log_index_not_in_use_says_whether_the_chain_has_no_node_or_only_nodes_at_home") {
        return;
    }
    use app::lang::{t, Key};
    use zikaron_seal::ground::{Chain, Standing};
    let (mut s, _) = author("idle-index");
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let place = app::nav::Place::Settings(app::nav::Section::Network);
    let preset = zikaron_anchor::deploy::ROWS.iter().find(|r| r.chain_id == 10).expect("a preset chain with a log index");
    for (nodes, want) in [(vec![], Some(Key::NetLogIndexNoNode)), (vec!["http://127.0.0.1:9"], Some(Key::NetLogIndexIdle)), (vec!["https://node.example"], None)] {
        let mut c = Chain::new(preset.chain_id, Standing::Watch, app::key::Address::parse(preset.registry).expect("a registry").0, 0);
        c.nodes = nodes.iter().map(|u| u.to_string()).collect();
        c.log_indexes = preset.log_indexes.iter().map(|u| u.to_string()).collect();
        s.settings.chains.clear();
        s.settings.put_chain(c);
        let (back, g) = app::window::probe_geometry(&ctx, s, app::window::Scene::Page(place), 1180.0, 4000.0);
        s = back;
        let said: Vec<Key> = [Key::NetLogIndexNoNode, Key::NetLogIndexIdle].into_iter().filter(|k| g.texts.iter().any(|(x, _)| x == t(*k))).collect();
        assert_eq!(said, want.into_iter().collect::<Vec<_>>(), "nodes {nodes:?}; victim: one with no node set up, told that every node is on this machine or a private network");
    }
}
