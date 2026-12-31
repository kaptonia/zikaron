use super::send_gates::{chain, first_param, node, Node, Reply, PLENTY};
use super::vault_open;
use app::action::{apply, Action, Applied};
use app::task::Kind;
use zikaron_seal::ground::{Chain, Standing};

const REGISTRY_CODE: &str = include_str!("../../../zikaron-send/tests/data/ZikaronRegistry.runtime.hex");
const REVOCATION_CODE: &str = include_str!("../../../zikaron-send/tests/data/ZikaronRevocation.runtime.hex");
const BOOK_CODE: &str = include_str!("../../../zikaron-send/tests/data/SuccessionBook.runtime.hex");
const REG: [u8; 20] = [0x11; 20];
const REV: [u8; 20] = [0x44; 20];
const BOOK: [u8; 20] = [0x55; 20];

fn hex(a: &[u8; 20]) -> String {
    zikaron::hexfmt::encode(a)
}

fn contracts(book_code: &'static str) -> Node {
    node(move |m, body| match m {
        "eth_chainId" => Reply::Result("\"0x7a69\"".into()),
        "eth_getCode" => {
            let at = first_param(body).to_ascii_lowercase();
            let code = if at == hex(&REG) {
                REGISTRY_CODE.trim()
            } else if at == hex(&REV) {
                REVOCATION_CODE.trim()
            } else if at == hex(&BOOK) {
                book_code.trim()
            } else {
                "0x"
            };
            Reply::Result(format!("\"{code}\""))
        }
        _ => Reply::Result("null".into()),
    })
}

fn shell_with_home(name: &str) -> (app::shell::Shell, std::path::PathBuf) {
    vault_open();
    let dir = std::env::temp_dir().join(format!("zk-chains-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let home = app::home::Home::open_or_create(&dir).expect("a home");
    shell.lock = Some(app::lock::take(&home).expect("the lock"));
    shell.home = Some(home);
    (shell, dir)
}

fn add(chain: &str, nodes: &str, registry: &str) -> Action {
    Action::AddChain { name: "私链".into(), chain: chain.into(), from_block: "3".into(), nodes: nodes.into(), rest: String::new(), log_indexes: String::new(), index_cleared: false, registry: registry.into(), revocations: hex(&REV), book: hex(&BOOK) }
}

fn refused(a: Applied) -> String {
    match a {
        Applied::Trouble(f) => f.said().split([' ', ':']).next().unwrap_or_default().to_string(),
        other => panic!("refused by name: {other:?}"),
    }
}

fn checked(shell: &mut app::shell::Shell) -> Vec<(app::own::Contract, zikaron_send::fingerprint::Checked)> {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !shell.drain().iter().any(|o| o.kind == Kind::ChainCheck) {
        assert!(std::time::Instant::now() < until, "the check landed");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    shell.chain_check.clone().map(|j| j.each).expect("the verdicts kept")
}

fn last_said(shell: &app::shell::Shell) -> String {
    shell.faults.last().map(|f| f.said().split([' ', ':']).next().unwrap_or_default().to_string()).unwrap_or_default()
}

#[test]
fn a_chain_is_added_only_when_its_three_contracts_pass_and_each_mismatch_is_named() {
    use zikaron_send::fingerprint::Checked;
    let (mut shell, dir) = shell_with_home("add");
    let good = contracts(BOOK_CODE);
    let reg = hex(&REG);
    for (a, k) in [(add("x", &good.url, &reg), "SETTINGS_SHAPE"), (add("31337", &good.url, "0x12"), "ADDRESS_SHAPE"), (add("31337", "", &reg), "FIELD_MISSING"), (add("31337", "ftp://a", &reg), "SETTINGS_SHAPE"), (add("9007199254740992", &good.url, &reg), "SETTINGS_SHAPE")] {
        assert_eq!(refused(apply(&mut shell, a)), k);
    }
    assert!(shell.settings.chains.is_empty(), "nothing written for a cell out of form");
    assert_eq!(apply(&mut shell, add("31338", &good.url, &reg)), Applied::Started(Kind::ChainCheck));
    let v = checked(&mut shell);
    assert!(v.iter().all(|(_, x)| matches!(x, Checked::OtherChain(c) if c == "0x7a69")), "the node serves another chain than the one typed: {v:?}");
    assert_eq!(last_said(&shell), "UNREACHABLE", "the node's side, said once and not as a missing contract");
    let tail = shell.faults.last().map(|f| f.tail_in(app::lang::Lang::En).to_string()).unwrap_or_default();
    assert!(tail.contains("31337") && !tail.contains("0x7a69") && tail.matches("31337").count() == 1, "the chain the node serves, once and in decimal: {tail}");
    assert!(shell.settings.chain(31338).is_none(), "not added");
    for (code, kind) in [("0x60", "NotPinned"), ("0x", "NoContract")] {
        let bad = contracts(if code == "0x60" { "0x60" } else { "0x" });
        assert_eq!(apply(&mut shell, add("31337", &bad.url, &reg)), Applied::Started(Kind::ChainCheck));
        let v = checked(&mut shell);
        let named: Vec<String> = v.iter().map(|(k, x)| format!("{}:{x:?}", k.word())).collect();
        assert!(v[0].1.passed() && v[1].1.passed() && format!("{:?}", v[2].1).starts_with(kind), "one contract named, the others pass: {named:?}");
        assert_eq!(last_said(&shell), "CONTRACT_CHECK", "{kind}");
        assert!(shell.settings.chain(31337).is_none(), "{kind}: zero written");
    }
    let dead = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        format!("http://{}", l.local_addr().expect("addr"))
    };
    assert_eq!(apply(&mut shell, add("31337", &dead, &reg)), Applied::Started(Kind::ChainCheck));
    assert!(checked(&mut shell).iter().all(|(_, x)| matches!(x, Checked::Down(_))), "no node answers");
    assert_eq!(last_said(&shell), "UNREACHABLE", "no node answering is no contract missing");
    assert!(shell.faults.last().is_some_and(|f| f.unanswered()), "unanswered, not refused");
    assert!(shell.settings.chain(31337).is_none());
    assert_eq!(apply(&mut shell, add("31337", &good.url, &reg)), Applied::Started(Kind::ChainCheck));
    assert!(checked(&mut shell).iter().all(|(_, x)| x.passed()), "the three pass");
    let c = shell.settings.chain(31337).cloned().expect("added");
    assert_eq!((c.standing, c.registry, c.revocations, c.book, c.from_block, c.name.as_deref(), c.nodes.clone()), (Standing::Watch, REG, Some(REV), Some(BOOK), 3, Some("私链"), vec![good.url.clone()]), "added to watch, every cell as typed");
    let on_disk = app::settings::Settings::read(&app::home::Home::bare(dir.clone())).expect("reads");
    assert_eq!(on_disk.chain(31337), Some(&c), "the record is this home's, on disk");
    assert_eq!(app::settings::Settings::read(&app::home::Home::open_or_create(dir.with_extension("other")).expect("another home")).expect("reads").chain(31337), None, "another home reads none of it");
    assert_eq!(refused(apply(&mut shell, add("31337", &good.url, &reg))), "NETWORK_LISTED", "one record a chain");
    assert_eq!(shell.settings.sites(31337).revocations, Some(REV), "the record's addresses are the ones read after");
    assert_eq!(apply(&mut shell, Action::RemoveChain { chain: "31337".into() }), Applied::ChainRemoved { chain: 31337 });
    assert_eq!(refused(apply(&mut shell, Action::RemoveChain { chain: "31337".into() })), "CHAIN_NOT_ADDED");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(dir.with_extension("other"));
}

#[test]
fn a_home_made_in_test_mode_adds_a_chain_of_its_own_moves_to_none_and_the_test_chain_is_otherwise_a_chain_like_any() {
    let (mut shell, dir) = shell_with_home("test-mode");
    let test = app::deploy::test_row().expect("test mode's row");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: test.name.into() }), Applied::NetworkChosen { .. }), "the switch turned on");
    assert!(shell.settings.test_mode() && shell.settings.chain_id() == Some(test.chain_id), "a home made in test mode carries the mark");
    assert!(app::settings::Settings::read(shell.home.as_ref().expect("home")).expect("read").test_mode(), "the mark is kept on disk");
    let good = contracts(BOOK_CODE);
    assert!(!matches!(apply(&mut shell, add("31337", &good.url, &hex(&REG))), Applied::Trouble(_)), "a chain of its own is added in test mode; victim: a tester who cannot watch a local chain beside the test set");
    let _ = checked(&mut shell);
    assert!(shell.settings.chain(31337).is_some_and(|c| c.standing == Standing::Watch), "watched");
    assert_eq!(refused(apply(&mut shell, add("10", &good.url, &hex(&REG)))), "TEST_MODE_FIXED", "a chain of the table is not added in test mode");
    assert_eq!(refused(apply(&mut shell, Action::MoveChain { chain: "31337".into() })), "TEST_MODE_FIXED");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }), "the switch turned off");
    assert!(!shell.settings.test_mode(), "the mark goes with it");
    shell.commit_settings(|s| {
        s.chains.clear();
        s.testing = false;
        s.put_write(test.chain_id, test.registry_address(), test.from_block, Vec::new());
        s.put_chain(Chain::new(31337, Standing::Watch, REG, 0));
    })
    .expect("a home writing to the test chain with no mark, as one made by custom or kept from before");
    assert!(!shell.settings.test_mode(), "the writing chain alone makes no test mode");
    assert!(!matches!(apply(&mut shell, add("10", &good.url, &hex(&REG))), Applied::Trouble(_)), "it adds a chain");
    let _ = checked(&mut shell);
    assert!(matches!(apply(&mut shell, Action::MoveChain { chain: "31337".into() }), Applied::Moved { .. }), "it moves off the test chain");
    assert!(matches!(apply(&mut shell, Action::MoveChain { chain: test.chain_id.to_string() }), Applied::Moved { .. }), "and back onto it, the test chain a chain like any");
    assert_eq!(shell.settings.chain_id(), Some(test.chain_id));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_writing_chain_moves_only_to_an_added_chain_and_back_and_the_two_are_kept() {
    let (mut shell, dir) = shell_with_home("move");
    shell
        .commit_settings(|s| {
            s.put_write(31337, app::key::Address(REG), 5, vec!["http://127.0.0.1:9".into()]);
            s.put_chain(Chain { nodes: vec!["http://127.0.0.1:8".into()], ..Chain::new(31338, Standing::Watch, [0x22; 20], 7) });
        })
        .expect("two chains");
    assert_eq!(refused(apply(&mut shell, Action::MoveChain { chain: "31339".into() })), "CHAIN_NOT_ADDED", "a chain not added");
    assert_eq!(refused(apply(&mut shell, Action::MoveChain { chain: "31337".into() })), "CHAIN_IN_BASIS", "the writing chain itself");
    assert_eq!(refused(apply(&mut shell, Action::MoveChain { chain: "x".into() })), "SETTINGS_SHAPE");
    assert_eq!(apply(&mut shell, Action::MoveChain { chain: "31338".into() }), Applied::Moved { queued: 0 });
    let w = shell.settings.write_chain().cloned().expect("a writing chain");
    assert_eq!((w.chain_id, w.registry, w.from_block, w.nodes.clone()), (31338, [0x22; 20], 7, vec!["http://127.0.0.1:8".to_string()]), "its own record's registry, start and nodes");
    assert_eq!(shell.settings.chain(31337).map(|c| c.standing), Some(Standing::Watch), "no ledger yet: the chain it left is one it watches");
    assert!(shell.endpoints.iter().all(|e| e.chain == 31338), "the shell's nodes follow at once: {:?}", shell.endpoints);
    assert_eq!(refused(apply(&mut shell, Action::RemoveChain { chain: "31338".into() })), "CHAIN_KEPT", "the writing chain");
    assert_eq!(apply(&mut shell, Action::MoveChain { chain: "31337".into() }), Applied::Moved { queued: 0 }, "and back");
    assert_eq!((shell.settings.chain_id(), shell.settings.from_block()), (Some(31337), 5), "the start it had");
    assert_eq!(shell.settings.chains.iter().filter(|c| c.chain_id == 31337).count(), 1, "one record a chain, whichever way it moved");
    shell.commit_settings(|s| s.put_chain(Chain::new(1, Standing::Earlier, [0x33; 20], 0))).expect("an earlier writing chain");
    assert_eq!(refused(apply(&mut shell, Action::RemoveChain { chain: "1".into() })), "CHAIN_KEPT", "an earlier writing chain");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn nodes_set_for_a_chain_leave_every_other_chains_nodes_as_they_are() {
    let (mut shell, dir) = shell_with_home("nodes");
    shell
        .commit_settings(|s| {
            s.put_write(31337, app::key::Address(REG), 0, vec!["http://127.0.0.1:1".into()]);
            s.put_chain(Chain { nodes: vec!["http://127.0.0.1:2".into()], ..Chain::new(10, Standing::Watch, [0x22; 20], 0) });
        })
        .expect("two chains");
    assert!(matches!(apply(&mut shell, Action::SetEndpoints { specs: "31337=http://127.0.0.1:3".into() }), Applied::Endpoints(1)));
    assert_eq!(shell.settings.chain(31337).map(|c| c.nodes.clone()), Some(vec!["http://127.0.0.1:3".to_string()]));
    assert_eq!(shell.settings.chain(10).map(|c| c.nodes.clone()), Some(vec!["http://127.0.0.1:2".to_string()]), "a chain not named is not touched");
    assert!(matches!(apply(&mut shell, Action::SetEndpoints { specs: "10=".into() }), Applied::Endpoints(1)));
    assert_eq!(shell.settings.chain(10).map(|c| c.nodes.len()), Some(0), "a chain named with no node: its nodes emptied");
    assert_eq!(refused(apply(&mut shell, Action::SetEndpoints { specs: "5=http://127.0.0.1:4".into() })), "CHAIN_NOT_ADDED");
    assert_eq!(refused(apply(&mut shell, Action::SetEndpoints { specs: String::new() })), "FIELD_MISSING");
    assert_eq!(shell.settings.chain(31337).map(|c| c.nodes.len()), Some(1), "nothing written by a refusal");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_old_home_reads_its_chains_and_the_machine_table_in_one_record_a_chain_and_keeps_them_once_opened() {
    if super::alone_in(module_path!(), "an_old_home_reads_its_chains_and_the_machine_table_in_one_record_a_chain_and_keeps_them_once_opened") {
        return;
    }
    vault_open();
    let machine = app::home::machine_dir().expect("the machine folder");
    let row = |chain: u64, reg: u8, url: &str| app::readnets::Net { chain_id: chain, registry: app::key::Address([reg; 20]), from_block: 4, nodes: vec![url.into()], name: Some("名".into()), sites: zikaron_anchor::revoke::Sites::table(chain) };
    app::readnets::write(&machine, &[row(10, 0x22, "https://o.example"), row(31337, 0x23, "https://dup.example"), row(10, 0x24, "https://second.example")]).expect("an old machine table");
    let base = std::env::temp_dir().join(format!("zk-chains-old-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let lay = |dir: &std::path::Path, chain: u64| {
        let h = app::home::Home::open_or_create(dir).expect("a home");
        let old = format!(r#"{{"chainId":{chain},"earlier":[{{"chainId":1,"fromBlock":2,"registry":"0x3333333333333333333333333333333333333333"}}],"endpoints":["{chain}=https://w.example","1=https://e.example"],"fromBlock":9,"registry":"0x1111111111111111111111111111111111111111","restApis":["https://api.etherscan.io/v2/api"],"role":"author"}}"#);
        app::local::put(&h.dir(app::home::Slot::Settings), app::settings::FILE, app::local::Doc::Settings, old.as_bytes()).expect("an old desk.json");
        h
    };
    let h = lay(&base.join("old"), 31337);
    let s = app::settings::Settings::read(&h).expect("reads");
    let got: Vec<(u64, Standing, u8)> = s.chains.iter().map(|c| (c.chain_id, c.standing, c.registry[0])).collect();
    assert_eq!(got, vec![(31337, Standing::Write, 0x11), (1, Standing::Earlier, 0x33), (10, Standing::Watch, 0x22)], "the writing chain, the earlier one and the machine table's other chain, each once");
    assert_eq!(s.chain(10).map(|c| (c.from_block, c.nodes.clone(), c.name.clone())), Some((4, vec!["https://o.example".to_string()], Some("名".to_string()))), "the table's cells read back the same");
    assert_eq!(s.chain(1).map(|c| (c.nodes.clone(), c.rest.len())), Some((vec!["https://e.example".to_string()], 1)), "nodes by their prefix, the REST row on the earlier chain too");
    let test = app::deploy::test_row().expect("test mode's row").chain_id;
    let t = app::settings::Settings::read(&lay(&base.join("test"), test)).expect("reads");
    assert!(t.chains.iter().any(|c| c.chain_id == 10 && c.standing == Standing::Watch), "a home writing to the test chain from before takes the machine table like any old home");
    assert!(!t.test_mode(), "and carries no test-mode mark");
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    super::seated(&mut shell, &base.join("old"));
    answers!(apply(&mut shell, Action::OpenHome { root: base.join("old").display().to_string() }), Applied::Homed { .. });
    let plain = String::from_utf8(app::local::read(&h.dir(app::home::Slot::Settings).join(app::settings::FILE), app::local::Doc::Settings).expect("opens").expect("written")).expect("utf-8");
    assert!(plain.contains("\"chains\":[") && !plain.contains("\"earlier\":[") && !plain.contains("\"endpoints\":[") && !plain.starts_with("{\"auditEvery\":300,\"capBytes\":4294967296,\"chainId\""), "the first writable opening keeps the new form alone: {plain}");
    std::fs::remove_file(app::readnets::path_in(&machine)).expect("the machine table gone");
    let again = app::settings::Settings::read(&h).expect("reads");
    assert!(again.chain(10).is_some_and(|c| c.standing == Standing::Watch), "the home keeps what it took");
    drop(shell);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn a_rest_row_is_its_chains_and_removing_it_keeps_the_key_another_chain_uses() {
    let (mut shell, dir) = shell_with_home("rest");
    shell
        .commit_settings(|s| {
            s.put_write(31337, app::key::Address(REG), 0, vec!["http://127.0.0.1:1".into()]);
            s.put_chain(Chain::new(10, Standing::Watch, [0x22; 20], 0));
            s.rest_on = true;
        })
        .expect("two chains");
    let base = "https://api.etherscan.io/v2/api";
    let key = app::secret::Secret::of("ETHERSCAN-CHAIN-KEY-4c1d");
    for chain in ["31337", "10"] {
        assert!(matches!(apply(&mut shell, Action::AddRest { chain: chain.into(), base: base.into(), key: key.clone() }), Applied::RestAdded { .. } | Applied::RestKeyed { .. }), "{chain}");
    }
    assert_eq!(shell.settings.rest_rows(), vec![(31337, base.to_string()), (10, base.to_string())], "one row a chain, the same service on two");
    let g = shell.settings.ground();
    assert_eq!(zikaron_send::node::nodes_of(&g, 10).len(), 1, "a chain is given its own rows alone");
    assert_eq!(zikaron_send::node::nodes_of(&g, 5).len(), 0, "a chain not added is given none");
    assert!(matches!(apply(&mut shell, Action::RemoveRest { chain: "10".into(), base: base.into() }), Applied::RestRemoved { left: 0 }));
    assert!(app::machine::read().expect("machine").rest_keys.of("api.etherscan.io").is_some(), "another chain still uses the service: its key stays");
    assert!(matches!(apply(&mut shell, Action::RemoveRest { chain: "31337".into(), base: base.into() }), Applied::RestRemoved { left: 0 }));
    assert!(app::machine::read().expect("machine").rest_keys.of("api.etherscan.io").is_none(), "the last row gone: the key with it");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_log_index_node_is_added_and_removed_beside_the_public_nodes_and_no_road_to_the_public_nodes_hands_it_out() {
    let (mut shell, dir) = shell_with_home("log-index");
    shell
        .commit_settings(|s| {
            s.put_write(31337, app::key::Address(REG), 0, vec!["http://127.0.0.1:1".into(), "http://127.0.0.1:2".into()]);
            s.put_chain(Chain::new(10, Standing::Watch, [0x22; 20], 0));
        })
        .expect("two chains");
    let url = "http://127.0.0.1:3/logs/x";
    assert!(matches!(apply(&mut shell, Action::AddLogIndex { chain: "31337".into(), url: url.into() }), Applied::LogIndexAdded { added: true, .. }));
    assert!(matches!(apply(&mut shell, Action::AddLogIndex { chain: "31337".into(), url: url.into() }), Applied::LogIndexAdded { added: false, .. }), "listed once");
    assert_eq!(shell.settings.chain(31337).map(|c| (c.log_indexes.clone(), c.nodes.len())), Some((vec![url.to_string()], 2)), "kept beside the public nodes, which are as they were");
    let g = shell.settings.ground();
    let public: Vec<String> = zikaron_send::node::settings_nodes(&g).iter().chain(zikaron_send::node::nodes_of(&g, 31337).iter()).chain(app::chainx::nodes_of(&shell.settings).iter()).map(|e| e.url.for_transport().to_string()).collect();
    assert!(!public.is_empty() && public.iter().all(|u| !u.contains("/logs/")), "no road to the public nodes hands out a log index node; victim: one whose receipts and balances are asked of a node that only reads logs: {public:?}");
    assert!(shell.endpoints.iter().all(|e| !e.url.for_transport().contains("/logs/")));
    assert!(app::chainx::chain_nodes(&g, 31337).iter().all(|u| !u.contains("/logs/")));
    assert_eq!(zikaron_send::node::log_indexes_of(&g), vec![(31337, url.to_string())]);
    assert_eq!(refused(apply(&mut shell, Action::AddLogIndex { chain: "5".into(), url: url.into() })), "CHAIN_NOT_ADDED");
    assert_eq!(refused(apply(&mut shell, Action::AddLogIndex { chain: "31337".into(), url: "not a node".into() })), "SETTINGS_SHAPE");
    assert_eq!(refused(apply(&mut shell, Action::RemoveLogIndex { chain: "10".into(), url: url.into() })), "NOT_IN_LIST", "not listed on that chain: named as such, not as a malformed setting; victim: one who removes a node already gone and is sent to check how the address is written");
    assert_eq!(refused(apply(&mut shell, Action::RemoveLogIndex { chain: "31337".into(), url: "not a node".into() })), "SETTINGS_SHAPE", "an address that does not read is still a malformed setting");
    assert!(matches!(apply(&mut shell, Action::RemoveLogIndex { chain: "31337".into(), url: zikaron_net::sayable(url) }), Applied::LogIndexRemoved { left: 0 }), "removed by the form the list shows; victim: one who copies the address the list says and cannot remove it");
    assert!(shell.settings.chain(31337).is_some_and(|c| c.log_indexes.is_empty() && c.nodes.len() == 2));
    let _ = std::fs::remove_dir_all(&dir);
}

fn author(key: &[u8; 32]) -> String {
    zikaron::hexfmt::encode(&zikaron::cryptox::address_of_privkey(key).expect("an address"))
}

fn signed(law: zikaron_glue::book::Law, key: &[u8; 32], kind: &str, seq: u64, prev: Option<&[u8]>, body: zikaron::json::Value) -> Vec<u8> {
    let prev = prev.map(|p| zikaron::hexfmt::encode(&zikaron_glue::book::entry_id(p)));
    let sealed = zikaron_glue::book::seal::<()>(law, &author(key), kind, seq, prev.as_deref(), body, |pre, domain| {
        let (_, digest) = zikaron::entry::presig_and_digest(pre, domain);
        let (r, s, v) = zikaron::cryptox::sign_digest(key, &digest).ok_or(())?;
        let mut raw = r.to_vec();
        raw.extend_from_slice(&s);
        raw.push(v);
        Ok(zikaron::hexfmt::encode(&raw))
    });
    match sealed {
        zikaron_glue::book::Sealed::Done(e) => e.bytes,
        _ => panic!("sealed {kind}"),
    }
}

fn fields(ms: &[(&str, zikaron::json::Value)]) -> zikaron::json::Value {
    zikaron::json::Value::Obj(ms.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
}

fn text(s: &str) -> zikaron::json::Value {
    zikaron::json::Value::Str(s.into())
}

fn id_of(b: &[u8]) -> String {
    zikaron::hexfmt::encode(&zikaron_glue::book::entry_id(b))
}

fn handover(key: &[u8; 32], seq: u64, prev: &[u8], to: &[u8; 32]) -> Vec<u8> {
    let body = fields(&[("effective", zikaron::json::Value::Int(1_700_000_000 + seq)), ("kind", text(zikaron_glue::book::HANDOVER_KIND)), ("statement_md", text("交给下一枚")), ("to", text(&author(to)))]);
    signed(zikaron_glue::book::Law::Two, key, "succession", seq, Some(prev), body)
}

const KA: [u8; 32] = [0x21; 32];
const KB: [u8; 32] = [0x22; 32];
const KC: [u8; 32] = [0x23; 32];

#[test]
fn a_ledger_continuing_an_old_one_takes_only_its_closing_succession_and_takes_it_first() {
    use zikaron_glue::book::Law;
    let old_genesis = signed(Law::One, &KA, "genesis", 0, None, fields(&[("statement_md", text("旧法的开端"))]));
    let old_note = signed(Law::One, &KA, "annotation", 1, Some(&old_genesis), fields(&[("note_md", text("旧法的注记"))]));
    let closing = signed(Law::One, &KA, "succession", 2, Some(&old_note), zikaron_glue::book::closing_body(&author(&KA), 1_700_000_000, "收尾"));
    let genesis = signed(Law::Two, &KA, "genesis", 0, None, zikaron_glue::book::genesis_body("新法的开端", Some((&author(&KA), &id_of(&closing)))));
    let handed = handover(&KA, 1, &genesis, &KB);
    let items = vec![handed.clone(), old_note, genesis, closing.clone(), old_genesis];
    assert_eq!(app::action::moved_ids(&items), vec![id_of(&closing), id_of(&handed)], "guards: the old segment gives the new chain its closing succession alone, before every entry of this law; victim: a reader who scans the new chain alone and cannot find the cut");
}

#[test]
fn a_migration_is_taken_and_the_genesis_and_notes_of_this_law_are_not() {
    use zikaron_glue::book::Law;
    let genesis = signed(Law::Two, &KA, "genesis", 0, None, zikaron_glue::book::genesis_body("开端", None));
    let note = signed(Law::Two, &KA, "annotation", 1, Some(&genesis), fields(&[("note_md", text("注记"))]));
    let migration = signed(Law::Two, &KA, "migration", 2, Some(&note), fields(&[("spec", text("zikaron/3")), ("statement_md", text("迁到下一版法"))]));
    let items = vec![note, migration.clone(), genesis];
    assert_eq!(app::action::moved_ids(&items), vec![id_of(&migration)], "guards: a migration goes to the new chain, the genesis and notes do not; victim: whoever pays the new chain's fee for entries the law does not carry");
}

#[test]
fn several_successions_go_to_the_new_chain_in_ledger_order() {
    use zikaron_glue::book::Law;
    let genesis = signed(Law::Two, &KA, "genesis", 0, None, zikaron_glue::book::genesis_body("开端", None));
    let first = handover(&KA, 1, &genesis, &KB);
    let note = signed(Law::Two, &KB, "annotation", 2, Some(&first), fields(&[("note_md", text("其间一句"))]));
    let second = handover(&KB, 3, &note, &KC);
    let third = handover(&KC, 4, &second, &KA);
    let items = vec![third.clone(), note, second.clone(), genesis, first.clone()];
    assert_eq!(app::action::moved_ids(&items), vec![id_of(&first), id_of(&second), id_of(&third)], "guards: successions reach the new chain in the order the ledger made them; victim: a reader of the new chain alone who reads the retirements out of order");
}

#[test]
fn what_the_new_chain_takes_leaves_out_what_is_anchored_there_or_already_queued_for_it() {
    use zikaron_glue::book::Law;
    let genesis = signed(Law::Two, &KA, "genesis", 0, None, zikaron_glue::book::genesis_body("开端", None));
    let first = handover(&KA, 1, &genesis, &KB);
    let second = handover(&KB, 2, &first, &KC);
    let third = handover(&KC, 3, &second, &KA);
    let items = vec![genesis, first.clone(), second.clone(), third.clone()];
    let mut q = app::queue::Queue { chain: 31337, ..Default::default() };
    assert_eq!(app::action::carried(&items, &q, 10), vec![id_of(&first), id_of(&second), id_of(&third)], "all three when the new chain holds none");
    q.anchored.push((id_of(&first), 10));
    let _ = q.push_on(&id_of(&second), 10, 1);
    let before = q.clone();
    assert_eq!(app::action::carried(&items, &q, 10), vec![id_of(&third)], "guards: an entry anchored on the target or already queued for it is not counted again; victim: whoever moves back to an earlier writing chain and is told of entries that will not be sent");
    assert_eq!(q, before, "the reckoning leaves the queue as it was");
    assert_eq!(app::action::carried(&items, &q, 31337), vec![id_of(&first), id_of(&second), id_of(&third)], "another chain's anchors do not count for this one");
}

#[test]
fn how_much_a_move_carries_is_said_only_where_there_is_a_ledger_to_carry_from() {
    let (mut shell, dir) = shell_with_home("carry");
    assert_eq!(app::action::to_carry(&shell, 10).ok().flatten(), None, "no writing chain: nothing to say");
    shell.commit_settings(|s| s.put_write(31337, app::key::Address(REG), 0, Vec::new())).expect("a writing chain");
    assert_eq!(app::action::to_carry(&shell, 10).ok().flatten(), None, "no entry yet: no count shown");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_chain_chosen_before_the_ledger_is_checked_then_written_to_and_refused_once_the_ledger_stands() {
    use zikaron_send::fingerprint::Checked;
    let (mut shell, dir) = shell_with_home("choose");
    shell.commit_settings(|s| s.put_write(1, app::key::Address([0x36; 20]), 0, vec!["https://mainnet.example".into()])).expect("the default row as the writing chain");
    let good = contracts(BOOK_CODE);
    let choose = |nodes: &str, book_cell: &str| Action::ChooseChain { name: "私链".into(), chain: "31337".into(), from_block: "3".into(), nodes: nodes.into(), rest: "https://api.etherscan.io/v2/api".into(), log_indexes: String::new(), index_cleared: false, registry: hex(&REG), revocations: hex(&REV), book: book_cell.into() };
    assert_eq!(refused(apply(&mut shell, choose(&good.url, "0x12"))), "ADDRESS_SHAPE", "a cell out of form is refused before any node is asked");
    let bad = contracts("0x");
    assert_eq!(apply(&mut shell, choose(&bad.url, &hex(&BOOK))), Applied::Started(Kind::ChainCheck));
    let v = checked(&mut shell);
    assert!(matches!(v[2].1, Checked::NoContract), "{v:?}");
    assert_eq!(shell.settings.chain_id(), Some(1), "a failed check writes nothing: the chain before stays");
    let judged = shell.chain_check.clone().expect("judged");
    assert_eq!(judged.cells[app::chainpages::CHAIN], "31337", "the judgement keeps the cells it judged");
    assert_eq!(apply(&mut shell, choose(&good.url, &hex(&BOOK))), Applied::Started(Kind::ChainCheck));
    assert!(checked(&mut shell).iter().all(|(_, x)| x.passed()));
    let w = shell.settings.write_chain().cloned().expect("a writing chain");
    assert_eq!((w.chain_id, w.registry, w.revocations, w.book, w.from_block, w.name.as_deref(), w.rest.len()), (31337, REG, Some(REV), Some(BOOK), 3, Some("私链"), 1), "the checked chain is the writing chain, every cell as typed; a REST row with no key here is kept");
    assert!(shell.settings.chain(1).is_none(), "the writing chain before it, which carried no anchor, is gone");
    assert_eq!(shell.settings.network.as_deref(), Some(app::deploy::CUSTOM));
    shell.rooted = true;
    assert_eq!(refused(apply(&mut shell, choose(&good.url, &hex(&BOOK)))), "NETWORK_OTHER_CHAIN", "guards: once the ledger stands only a move changes the writing chain; victim: a writer whose anchors would be left behind");
    let _ = std::fs::remove_dir_all(&dir);
    let ctx = zikaron_ui::egui::Context::default();
    let mut homeless = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    assert_eq!(refused(apply(&mut homeless, choose(&good.url, &hex(&BOOK)))), "NO_HOME", "no home: nothing to write the chain into");
}

#[test]
fn a_watched_chains_nodes_change_its_own_reading_alone() {
    let (mut shell, dir) = shell_with_home("watched-nodes");
    shell
        .commit_settings(|s| {
            s.put_write(31337, app::key::Address(REG), 0, vec!["http://127.0.0.1:1".into()]);
            s.put_chain(Chain { nodes: vec!["http://127.0.0.1:2".into()], ..Chain::new(10, Standing::Watch, [0x22; 20], 0) });
            s.network = Some("kept".into());
        })
        .expect("two chains");
    let each = |c: zikaron_send::fingerprint::Checked| -> app::own::Verdicts { app::own::Contract::ALL.iter().map(|k| (*k, c.clone())).collect() };
    shell.chain_reads = vec![(10, each(zikaron_send::fingerprint::Checked::Pass(1))), (31337, each(zikaron_send::fingerprint::Checked::Pass(1)))];
    shell.audit_asked = Some(7);
    assert!(matches!(apply(&mut shell, Action::SetEndpoints { specs: "10=http://127.0.0.1:3".into() }), Applied::Endpoints(_)));
    assert_eq!(shell.chain_reads.iter().map(|(c, _)| *c).collect::<Vec<_>>(), vec![31337], "the changed chain's reading is void, the other kept");
    assert_eq!(shell.audit_asked, Some(7), "guards: the writing side is untouched; victim: whoever edits a watched chain's nodes and must wait out another self-audit before a move");
    assert_eq!(shell.settings.network.as_deref(), Some("kept"), "the writing chain's network name stays");
    assert!(matches!(apply(&mut shell, Action::SetEndpoints { specs: "31337=http://127.0.0.1:4".into() }), Applied::Endpoints(_)));
    assert!(shell.chain_reads.is_empty() && shell.audit_asked.is_none(), "the writing chain's nodes move the writing side as before");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn one_answer_names_the_network_shown_and_the_name_sent() {
    use app::own::NetPick;
    for (name, pick) in [("mainnet", NetPick::Main), ("sepolia", NetPick::Test), ("op-sepolia", NetPick::Test), ("custom", NetPick::Custom), ("op-mainnet", NetPick::Main), ("arbitrum-one", NetPick::Main), ("undecided", NetPick::Main)] {
        assert_eq!(NetPick::of_name(name), pick, "{name}");
    }
    assert_eq!(NetPick::of_name("op-mainnet").name(), app::deploy::DEFAULT, "guards: an old name is shown as the default row and the default row is what is sent; victim: whoever sees one network and gets another");
    assert_eq!(NetPick::of_chain(1), NetPick::Main);
    assert_eq!(NetPick::of_chain(11_155_111), NetPick::Custom, "the test chain by itself is a chain like any");
    assert_eq!(NetPick::of_chain(10), NetPick::Custom);
    let mut s = app::settings::Settings::default();
    assert_eq!(app::own::net_pick(Some(&s), None, "sepolia"), NetPick::Test, "no writing chain: the name waiting to be chosen");
    s.put_write(10, app::key::Address([0x36; 20]), 0, Vec::new());
    assert_eq!(app::own::net_pick(Some(&s), None, "mainnet"), NetPick::Custom, "a writing chain: the chain itself");
    s.put_write(11_155_111, app::key::Address([0x36; 20]), 0, Vec::new());
    assert_eq!(app::own::net_pick(Some(&s), None, "mainnet"), NetPick::Custom, "writing to the test chain with no mark is custom");
    s.testing = true;
    assert_eq!(app::own::net_pick(Some(&s), None, "mainnet"), NetPick::Test, "the mark alone makes test mode");
    assert_eq!(app::own::net_pick(Some(&s), Some("mainnet"), "custom"), NetPick::Main, "what was just picked stands until it is sent");
}

#[test]
fn the_new_and_imported_identitys_network_is_the_default_row_or_custom_with_test_mode_a_switch() {
    use app::lang::{t, Key};
    if super::alone_in(module_path!(), "the_new_and_imported_identitys_network_is_the_default_row_or_custom_with_test_mode_a_switch") {
        return;
    }
    let ctx = zikaron_ui::egui::Context::default();
    vault_open();
    let mut s = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    for scene in ["IdNew", "IdImportWords"] {
        let sc = app::window::scenes(app::roles::Role::Author).into_iter().find(|sc| sc.name().starts_with(&format!("sheet {scene} "))).unwrap_or_else(|| panic!("{scene} among the scenes"));
        let (back, g) = app::window::probe_geometry(&ctx, s, sc, 1180.0, 760.0);
        s = back;
        let texts: Vec<&str> = g.texts.iter().map(|(x, _)| x.as_str()).collect();
        assert!(texts.contains(&t(Key::ChainTagTest)), "{scene}: test mode is a switch of its own: {texts:?}");
        assert!(!texts.contains(&t(Key::DeploySepolia)) && !texts.contains(&t(Key::ChainOpMainnet)) && !texts.contains(&t(Key::ChainArbitrumOne)), "{scene}: no other row of the table offered: {texts:?}");
    }
}

#[test]
fn a_kits_stated_chain_is_in_the_home_whichever_of_the_three_standings_holds_it() {
    let held = vec![Chain::new(31337, Standing::Write, REG, 0), Chain::new(10, Standing::Earlier, [0x22; 20], 5), Chain::new(8453, Standing::Watch, [0x33; 20], 7)];
    let on = |chain_id: u64, registry: [u8; 20]| app::kitsindex::AnchoredOn { chain_id, from_block: 0, registry: hex(&registry) };
    for (chain, registry) in [(31337, REG), (10, [0x22; 20]), (8453, [0x33; 20])] {
        assert!(app::widex::listed(Some(&on(chain, registry)), &held), "chain {chain} is this home's");
    }
    assert!(!app::widex::listed(Some(&on(10, REG)), &held), "a chain of the home under another registry");
    assert!(!app::widex::listed(Some(&on(5, REG)), &held), "a chain the home has not added");
    assert!(app::widex::listed(None, &held), "a kit that states no chain");
}

#[test]
fn a_watched_chain_is_read_by_its_own_nodes_and_with_rest_on_by_its_own_rest_rows() {
    let (mut shell, dir) = shell_with_home("watch-rest");
    let base = "https://api.etherscan.io/v2/api";
    shell
        .commit_settings(|s| {
            s.put_write(31337, app::key::Address(REG), 0, vec!["http://127.0.0.1:1".into()]);
            let mut w = Chain::new(10, Standing::Watch, [0x22; 20], 0);
            w.nodes = vec!["http://127.0.0.1:2".into()];
            w.rest = vec![base.into()];
            s.put_chain(w);
            s.put_chain(Chain::new(8453, Standing::Watch, [0x33; 20], 0));
            s.rest_on = true;
        })
        .expect("three chains");
    let nets = shell.settings.watched();
    let ten = nets.iter().find(|n| n.chain_id == 10).expect("the watched chain");
    assert_eq!(ten.nodes.len(), 2, "its node and its REST row");
    assert_eq!(ten.nodes[0], "http://127.0.0.1:2");
    assert!(zikaron_anchor::rest::of_lane(&ten.nodes[1]).is_some(), "the second is its REST lane");
    assert!(nets.iter().find(|n| n.chain_id == 8453).is_some_and(|n| n.nodes.is_empty()), "a chain with neither is asked nothing");
    shell.commit_settings(|s| s.rest_on = false).expect("REST off");
    assert_eq!(shell.settings.watched().iter().find(|n| n.chain_id == 10).map(|n| n.nodes.clone()), Some(vec!["http://127.0.0.1:2".to_string()]), "with REST off its node alone");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_rest_key_stays_while_any_home_of_this_machine_has_a_row_of_its_service_or_is_not_read() {
    let base = "https://api.etherscan.io/v2/api";
    let with = |rows: &[&str]| {
        let mut s = app::settings::Settings::default();
        let mut c = Chain::new(10, Standing::Watch, [0x22; 20], 0);
        c.rest = rows.iter().map(|r| r.to_string()).collect();
        s.chains.push(c);
        s
    };
    let service = "api.etherscan.io";
    assert!(!app::action::key_read_in(service, &with(&[]), Some(vec![Ok(with(&[]))])), "no home reads it: it goes");
    assert!(app::action::key_read_in(service, &with(&[base]), Some(Vec::new())), "this home still has a row of it");
    assert!(app::action::key_read_in(service, &with(&[]), Some(vec![Ok(with(&[])), Ok(with(&[base]))])), "another home's row reads it");
    assert!(app::action::key_read_in(service, &with(&[]), Some(vec![Err(app::fault::Fault::known(app::fault::Known::SettingsShape, String::new()))])), "a home not read keeps it");
    assert!(app::action::key_read_in(service, &with(&[]), None), "the homes not listed keep it");
    assert!(!app::action::key_read_in(service, &with(&["https://api.basescan.org/api"]), Some(Vec::new())), "a row of another service does not read it");
}

#[test]
fn the_key_an_audit_of_another_is_kept_under_carries_the_chains_written_to_before() {
    let reg = app::key::Address(REG);
    let ground = |earlier: Vec<app::auditx::Window>| app::auditx::Ground { chain: 31337, registry: reg, from_block: 0, to_block: 0, senders: Vec::new(), earlier, sites: zikaron_anchor::revoke::Sites::table(31337) };
    let before = app::auditx::Window { chain: 10, registry: app::key::Address([0x22; 20]), from_block: 5, to_block: 5, sites: zikaron_anchor::revoke::Sites::table(10) };
    let alone = app::widex::basis_key(Some(&ground(Vec::new())), &[]);
    let moved_back = app::widex::basis_key(Some(&ground(vec![before])), &[]);
    assert_ne!(alone, moved_back, "moved away and back, the chain left is part of what was read; victim: a reader handed an audit that never read that chain");
    assert_eq!(app::readerx::audit_key("t", "w", &[], Some(&ground(Vec::new())), &[]), app::readerx::audit_key("t", "w", &[], Some(&ground(Vec::new())), &[]));
    assert_ne!(app::readerx::audit_key("t", "w", &[], Some(&ground(Vec::new())), &[]), app::readerx::audit_key("t", "w", &[], Some(&ground(vec![app::auditx::Window { chain: 10, registry: app::key::Address([0x22; 20]), from_block: 5, to_block: 5, sites: zikaron_anchor::revoke::Sites::table(10) }])), &[]));
}

#[test]
fn a_home_with_no_ledger_takes_the_row_chosen_even_once_its_nodes_were_changed_and_keeps_them_for_its_own_row() {
    let (mut shell, dir) = shell_with_home("rechoose");
    let main = app::deploy::named(app::deploy::DEFAULT).expect("the default row");
    let test = app::deploy::test_row().expect("the test row");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }));
    let own = format!("{}=https://own-node.example", main.chain_id);
    let _ = apply(&mut shell, Action::SetEndpoints { specs: own.clone() });
    assert_eq!(shell.settings.network, None, "a node changed clears the name kept");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }));
    assert_eq!(shell.settings.endpoints(), vec![own.clone()], "its own row chosen again: the home as it was, its own node kept");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: test.name.into() }), Applied::NetworkChosen { .. }));
    assert_eq!(shell.settings.chain_id(), Some(test.chain_id), "test mode chosen is the test chain; victim: a writer who would open a ledger on the main chain believing it a test");
    assert!(shell.settings.test_mode(), "with its mark");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }));
    assert!(shell.settings.chain_id() == Some(main.chain_id) && !shell.settings.test_mode(), "and off again, the default row with no mark");
    shell.rooted = true;
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: test.name.into() }), Applied::Trouble(_)), "a home with a ledger keeps its chain");
    assert_eq!(shell.settings.chain_id(), Some(main.chain_id));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_home_watching_a_chain_is_refused_test_mode_by_name_until_the_chain_is_removed() {
    if super::alone_in(module_path!(), "a_home_watching_a_chain_is_refused_test_mode_by_name_until_the_chain_is_removed") {
        return;
    }
    let (mut shell, dir) = shell_with_home("watch-test");
    let test = app::deploy::test_row().expect("the test row");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }));
    shell.commit_settings(|s| s.put_chain(Chain::new(31_337, Standing::Watch, [0x22; 20], 0))).expect("a watched chain of its own");
    let machine_before = app::machine::read().ok().and_then(|m| m.network);
    assert_eq!(refused(apply(&mut shell, Action::ChooseNetwork { name: test.name.into() })), "TEST_MODE_WATCHING", "victim: one whose test home would read a chain its page does not show");
    assert!(!shell.settings.test_mode() && shell.settings.chain(31_337).is_some(), "nothing moves");
    assert_eq!(app::machine::read().ok().and_then(|m| m.network), machine_before, "the machine's choice neither");
    assert!(matches!(apply(&mut shell, Action::RemoveChain { chain: "31337".into() }), Applied::ChainRemoved { .. }));
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: test.name.into() }), Applied::NetworkChosen { .. }));
    assert!(shell.settings.test_mode() && shell.settings.watched().iter().map(|n| n.chain_id).collect::<Vec<_>>() == vec![11_155_420, BASE_SEPOLIA], "removed first, then test mode, watching OP Sepolia and Base Sepolia");
    let _ = std::fs::remove_dir_all(&dir);
}

const OP_SEPOLIA: u64 = 11_155_420;
const BASE_SEPOLIA: u64 = 84_532;

fn table_contracts(chain_hex: &'static str, chain: u64) -> Node {
    let at = |k: app::own::Contract| k.table(chain).map(|a| a.hex()).unwrap_or_default();
    let (reg, rev, book) = (at(app::own::Contract::Registry), at(app::own::Contract::Revocations), at(app::own::Contract::Book));
    node(move |m, body| match m {
        "eth_chainId" => Reply::Result(format!("\"{chain_hex}\"")),
        "eth_getCode" => {
            let at = first_param(body).to_ascii_lowercase();
            let code = if at == reg {
                REGISTRY_CODE.trim()
            } else if at == rev {
                REVOCATION_CODE.trim()
            } else if at == book {
                BOOK_CODE.trim()
            } else {
                "0x"
            };
            Reply::Result(format!("\"{code}\""))
        }
        _ => Reply::Result("null".into()),
    })
}

fn set_of(s: &app::settings::Settings) -> Vec<(u64, Standing)> {
    s.chains.iter().map(|c| (c.chain_id, c.standing)).collect()
}

fn laid_as_the_table(s: &app::settings::Settings, name: &str) {
    for c in &s.chains {
        let row = app::deploy::KNOWN.iter().find(|d| d.chain_id == c.chain_id).unwrap_or_else(|| panic!("{name}: {} a row of the table", c.chain_id));
        assert_eq!(c.nodes, row.nodes.iter().map(|u| u.to_string()).collect::<Vec<_>>(), "{name}: {} laid with the row's public nodes", c.chain_id);
        assert_eq!(c.log_indexes, row.log_indexes.iter().map(|u| u.to_string()).collect::<Vec<_>>(), "{name}: {} laid with the row's log index at once; victim: a chain asking its public nodes for logs until the next opening", c.chain_id);
        assert!(zikaron_anchor::deploy::keeps_its_nodes(c.chain_id, &c.registry, &c.nodes), "{name}: {} its log index in use", c.chain_id);
    }
}

#[test]
fn test_mode_writes_to_sepolia_and_watches_op_sepolia_whichever_row_is_named() {
    let (mut shell, dir) = shell_with_home("test-set");
    let op = app::deploy::named("op-sepolia").expect("OP Sepolia is a row");
    for name in ["op-sepolia", "sepolia"] {
        assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: name.into() }), Applied::NetworkChosen { .. }), "{name}");
        assert!(shell.settings.test_mode(), "{name}: test mode");
        assert_eq!(set_of(&shell.settings), vec![(11_155_111, Standing::Write), (OP_SEPOLIA, Standing::Watch), (BASE_SEPOLIA, Standing::Watch)], "{name}: guards the set laid whole on a new test home, the three as the main mode's; victim: one trying an L2 in test mode");
        let c = shell.settings.chain(OP_SEPOLIA).cloned().expect("OP Sepolia laid");
        assert_eq!((c.registry, c.from_block, c.revocations, c.book), (op.registry_address().0, 52_436_763, zikaron_anchor::revoke::at(OP_SEPOLIA), zikaron_anchor::book::at(OP_SEPOLIA)), "{name}: the table's three contracts");
        assert_eq!(c.nodes, op.nodes.iter().map(|u| u.to_string()).collect::<Vec<_>>(), "{name}: the row's nodes");
        laid_as_the_table(&shell.settings, name);
        assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }));
        assert!(!shell.settings.test_mode(), "{name}: off again");
        laid_as_the_table(&shell.settings, name);
        assert_eq!(set_of(&shell.settings), vec![(1, Standing::Write), (10, Standing::Watch), (8_453, Standing::Watch)], "{name}: the main home carries no test chain and lays the main presets");
    }
    let on_disk = app::settings::Settings::read(shell.home.as_ref().expect("home")).expect("reads");
    assert_eq!(set_of(&on_disk), vec![(1, Standing::Write), (10, Standing::Watch), (8_453, Standing::Watch)], "and on disk");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_test_home_adds_and_removes_a_chain_of_its_own_and_moves_or_removes_none_of_its_set() {
    let (mut shell, dir) = shell_with_home("test-set-fixed");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: "sepolia".into() }), Applied::NetworkChosen { .. }));
    let set = set_of(&shell.settings);
    let good = contracts(BOOK_CODE);
    assert!(!matches!(apply(&mut shell, add("31337", &good.url, &hex(&REG))), Applied::Trouble(_)), "a chain of its own is added");
    let _ = checked(&mut shell);
    assert!(shell.settings.chain(31337).is_some(), "watched beside the set");
    assert!(matches!(apply(&mut shell, Action::RemoveChain { chain: "31337".into() }), Applied::ChainRemoved { .. }), "and removed");
    let base = app::deploy::named("base").expect("Base is a row");
    let cells = app::own::preset_cells(base);
    let preset = Action::AddChain { name: cells[0].clone(), chain: cells[1].clone(), from_block: cells[2].clone(), nodes: cells[3].clone(), rest: cells[4].clone(), log_indexes: cells[5].clone(), index_cleared: false, registry: cells[6].clone(), revocations: cells[7].clone(), book: cells[8].clone() };
    assert_eq!(refused(apply(&mut shell, preset)), "TEST_MODE_FIXED", "a preset of the main mode is not added in test mode");
    assert_eq!(refused(apply(&mut shell, Action::MoveChain { chain: OP_SEPOLIA.to_string() })), "TEST_MODE_FIXED", "move");
    assert_eq!(refused(apply(&mut shell, Action::RemoveChain { chain: OP_SEPOLIA.to_string() })), "TEST_MODE_FIXED", "remove; victim: one whose test home would lose its L2");
    assert_eq!(refused(apply(&mut shell, Action::RemoveChain { chain: "11155111".into() })), "CHAIN_KEPT", "the writing chain as before");
    assert_eq!(set_of(&shell.settings), set, "the set as it was");
    let words = app::lang::t(app::lang::Key::FaultWhatTestModeFixed);
    assert!(words.contains("移除") || words.contains("remove"), "the sentence says removal: {words}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_main_home_lists_no_test_row_as_preset_and_adds_one_by_its_cells_as_before() {
    let presets: Vec<u64> = app::deploy::of_kind(app::deploy::Kind::Preset).map(|d| d.chain_id).collect();
    assert!(!presets.contains(&OP_SEPOLIA) && !presets.contains(&11_155_111), "neither test row is a preset: {presets:?}");
    let (mut shell, dir) = shell_with_home("main-op-sepolia");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }));
    let node = table_contracts("0xaa37dc", OP_SEPOLIA);
    let at = |k: app::own::Contract| k.table(OP_SEPOLIA).map(|a| a.hex()).unwrap_or_default();
    let cells = Action::AddChain { name: String::new(), chain: OP_SEPOLIA.to_string(), from_block: "52436763".into(), nodes: node.url.clone(), rest: String::new(), log_indexes: String::new(), index_cleared: false, registry: at(app::own::Contract::Registry), revocations: at(app::own::Contract::Revocations), book: at(app::own::Contract::Book) };
    assert_eq!(apply(&mut shell, cells), Applied::Started(Kind::ChainCheck));
    assert!(checked(&mut shell).iter().all(|(_, x)| x.passed()), "the three pass");
    assert_eq!(set_of(&shell.settings), vec![(1, Standing::Write), (10, Standing::Watch), (8_453, Standing::Watch), (OP_SEPOLIA, Standing::Watch)], "added by its cells as any chain, no test mode");
    assert!(!shell.settings.test_mode());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_old_home_on_a_preset_row_takes_its_log_index_node_on_opening_and_one_removed_stays_removed() {
    if super::alone_in(module_path!(), "an_old_home_on_a_preset_row_takes_its_log_index_node_on_opening_and_one_removed_stays_removed") {
        return;
    }
    vault_open();
    let dir = std::env::temp_dir().join(format!("zk-chains-old-index-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let row = app::deploy::named("mainnet").expect("the mainnet row");
    let (own, public) = (dir.join("own"), dir.join("public"));
    for (at, nodes) in [(&dir, vec![row.nodes[0].to_string()]), (&own, vec!["http://127.0.0.1:9".to_string()]), (&public, vec!["https://own.example".to_string()])] {
        let h = app::home::Home::open_or_create(at).expect("a home");
        let mut s = app::settings::Settings::read(&h).expect("reads");
        s.chains = vec![Chain { nodes, ..Chain::new(row.chain_id, Standing::Write, row.registry_address().0, row.from_block) }];
        s.write(&h).expect("a home written before log index nodes");
    }
    let indexes = |shell: &app::shell::Shell| shell.settings.chain(row.chain_id).map(|c| c.log_indexes.clone()).unwrap_or_default();
    let shell = opened_test_home(&dir);
    assert_eq!(indexes(&shell), vec![row.log_indexes[0].to_string()], "opened, the old home takes the row's log index node; victim: one whose wide log reads the public nodes refuse");
    assert_eq!(shell.settings.chain(row.chain_id).map(|c| c.nodes.clone()), Some(vec![row.nodes[0].to_string()]), "its public nodes as they were");
    let on_disk = app::settings::Settings::read(shell.home.as_ref().expect("a home")).expect("reads");
    assert_eq!(on_disk.chain(row.chain_id).map(|c| c.log_indexes.clone()), Some(vec![row.log_indexes[0].to_string()]), "kept on disk");
    drop(shell);
    let mut shell = opened_test_home(&dir);
    assert_eq!(indexes(&shell), vec![row.log_indexes[0].to_string()], "taken once");
    let read = |shell: &app::shell::Shell| app::chainx::log_indexes_of(&shell.settings).into_iter().map(|(_, u)| u).collect::<Vec<_>>();
    assert_eq!(read(&shell), vec![row.log_indexes[0].to_string()], "read while the chain reads a public node");
    let put = |shell: &mut app::shell::Shell, nodes: Vec<String>| shell.commit_settings(|s| if let Some(c) = s.chain_mut(row.chain_id) { c.nodes = nodes }).expect("saved");
    put(&mut shell, vec!["http://127.0.0.1:9".into()]);
    assert!(read(&shell).is_empty(), "the public nodes all the owner's: the seeded log index node is not read; victim: one on a fork whose own anchors would read as not on chain");
    assert_eq!(indexes(&shell), vec![row.log_indexes[0].to_string()], "and still listed");
    let hand = "http://127.0.0.1:11/logs";
    assert!(matches!(apply(&mut shell, Action::AddLogIndex { chain: row.chain_id.to_string(), url: hand.into() }), Applied::LogIndexAdded { added: true, .. }));
    assert_eq!(read(&shell), vec![hand.to_string()], "one added by hand is read");
    assert!(matches!(apply(&mut shell, Action::RemoveLogIndex { chain: row.chain_id.to_string(), url: hand.into() }), Applied::LogIndexRemoved { left: 1 }));
    put(&mut shell, vec![row.nodes[0].to_string()]);
    assert_eq!(read(&shell), vec![row.log_indexes[0].to_string()], "a public node put back: read again");
    assert!(matches!(apply(&mut shell, Action::RemoveLogIndex { chain: row.chain_id.to_string(), url: row.log_indexes[0].into() }), Applied::LogIndexRemoved { left: 0 }));
    drop(shell);
    let shell = opened_test_home(&dir);
    assert!(indexes(&shell).is_empty(), "one the owner removed is not put back at the next opening; victim: one whose removal is undone each time");
    drop(shell);
    let shell = opened_test_home(&own);
    assert!(indexes(&shell).is_empty(), "a home reading through nodes on this machine alone takes none; victim: one on a local fork whose logs would come from the real chain");
    drop(shell);
    let mut shell = opened_test_home(&public);
    assert_eq!(indexes(&shell), vec![row.log_indexes[0].to_string()], "a home reading a known chain through its own public node takes it too; victim: one whose node refuses a wide log read");
    assert!(matches!(apply(&mut shell, Action::RemoveLogIndex { chain: row.chain_id.to_string(), url: row.log_indexes[0].into() }), Applied::LogIndexRemoved { left: 0 }));
    drop(shell);
    let shell = opened_test_home(&public);
    assert!(indexes(&shell).is_empty(), "and one removed there stays removed");
    drop(shell);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_old_home_on_the_nodes_it_was_shipped_with_reads_through_todays_from_its_first_opening_and_what_its_owner_sets_after_stays() {
    if super::alone_in(module_path!(), "an_old_home_on_the_nodes_it_was_shipped_with_reads_through_todays_from_its_first_opening_and_what_its_owner_sets_after_stays") {
        return;
    }
    vault_open();
    let base = std::env::temp_dir().join(format!("zk-chains-shipped-nodes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (sepolia, op) = (app::deploy::named("sepolia").expect("a row"), app::deploy::named("op-sepolia").expect("a row"));
    let shipped = |id: u64| zikaron_anchor::deploy::SHIPPED.iter().find(|(c, _)| *c == id).map(|(_, t)| t.iter().map(|x| x.to_string()).collect::<Vec<_>>()).expect("a table shipped before");
    let today = |d: &app::deploy::Deployment| d.nodes.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let laid = |d: &app::deploy::Deployment, standing, nodes: Vec<String>| Chain { nodes, ..Chain::new(d.chain_id, standing, d.registry_address().0, d.from_block) };
    let own = vec!["https://own.example".to_string()];
    let write = |at: &std::path::Path, chains: Vec<Chain>| {
        let h = app::home::Home::open_or_create(at).expect("a home");
        let mut s = app::settings::Settings::read(&h).expect("reads");
        s.chains = chains;
        s.write(&h).expect("a home written by an older version");
    };
    let nodes = |s: &app::settings::Settings, id: u64| s.chain(id).map(|c| c.nodes.clone()).unwrap_or_default();
    let specs = |list: Vec<String>| list.iter().map(|u| format!("{}={u}", sepolia.chain_id)).collect::<Vec<_>>().join(" ");
    let dir = base.join("shipped");
    write(&dir, vec![laid(sepolia, Standing::Write, shipped(sepolia.chain_id)), laid(op, Standing::Watch, own.clone())]);
    let shell = opened_test_home(&dir);
    assert_eq!(nodes(&shell.settings, sepolia.chain_id), today(sepolia), "opened, the old home is on today's table; victim: one whose key change stands still behind a node that answers nothing");
    let asked: Vec<String> = shell.endpoints.iter().filter(|e| e.chain == sepolia.chain_id).map(|e| e.url.for_transport().to_string()).collect();
    assert_eq!(asked, today(sepolia), "and asks it from this opening on");
    assert_eq!(nodes(&shell.settings, op.chain_id), own, "a chain on the owner's own nodes is as it was");
    let on_disk = app::settings::Settings::read(shell.home.as_ref().expect("a home")).expect("reads");
    assert_eq!(nodes(&on_disk, sepolia.chain_id), today(sepolia), "kept on disk");
    drop(shell);
    for after in [today(sepolia)[..2].to_vec(), shipped(sepolia.chain_id)] {
        let mut shell = opened_test_home(&dir);
        assert!(!matches!(apply(&mut shell, Action::SetEndpoints { specs: specs(after.clone()) }), Applied::Trouble(_)), "the owner sets them");
        drop(shell);
        let shell = opened_test_home(&dir);
        assert_eq!(nodes(&shell.settings, sepolia.chain_id), after, "left as set; victim: one whose change is undone at each opening");
        drop(shell);
    }
    let dir = base.join("own-then-old");
    write(&dir, vec![laid(sepolia, Standing::Write, own.clone())]);
    let mut shell = opened_test_home(&dir);
    assert!(!matches!(apply(&mut shell, Action::SetEndpoints { specs: specs(shipped(sepolia.chain_id)) }), Applied::Trouble(_)), "nodes typed that are the old table's");
    drop(shell);
    let shell = opened_test_home(&dir);
    assert_eq!(nodes(&shell.settings, sepolia.chain_id), shipped(sepolia.chain_id), "typed by the owner, so theirs");
    drop(shell);
    let _ = std::fs::remove_dir_all(&base);
}

fn opened_test_home(dir: &std::path::Path) -> app::shell::Shell {
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    super::seated(&mut shell, dir);
    answers!(apply(&mut shell, Action::OpenHome { root: dir.display().to_string() }), Applied::Homed { .. });
    shell
}

fn filled(shell: &mut app::shell::Shell) -> bool {
    if !shell.tasks.in_flight(Kind::TestChains) {
        return false;
    }
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !shell.drain().iter().any(|o| o.kind == Kind::TestChains) {
        assert!(std::time::Instant::now() < until, "the fill landed");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    true
}

#[test]
fn an_old_main_home_with_one_chain_keeps_one_chain_on_opening() {
    if super::alone_in(module_path!(), "an_old_main_home_with_one_chain_keeps_one_chain_on_opening") {
        return;
    }
    vault_open();
    let dir = std::env::temp_dir().join(format!("zk-chains-old-main-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let main = app::deploy::named(app::deploy::DEFAULT).expect("the main row");
    {
        let h = app::home::Home::open_or_create(&dir).expect("a home");
        let mut s = app::settings::Settings::read(&h).expect("reads");
        s.put_write(main.chain_id, main.registry_address(), main.from_block, vec!["http://127.0.0.1:9".into()]);
        s.network = Some(main.name.to_string());
        s.write(&h).expect("an old main home: mainnet alone");
    }
    for _ in 0..2 {
        let mut shell = opened_test_home(&dir);
        assert!(!filled(&mut shell), "no background read of the presets");
        assert_eq!(set_of(&shell.settings), vec![(main.chain_id, Standing::Write)], "guards a main home from before left as it was; victim: one who removed OP Mainnet or Base and finds it back");
        drop(shell);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_old_test_home_takes_op_sepolia_on_opening_once_its_contracts_pass_and_never_twice() {
    if super::alone_in(module_path!(), "an_old_test_home_takes_op_sepolia_on_opening_once_its_contracts_pass_and_never_twice") {
        return;
    }
    vault_open();
    let dir = std::env::temp_dir().join(format!("zk-chains-old-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let test = app::deploy::test_row().expect("the test row");
    {
        let h = app::home::Home::open_or_create(&dir).expect("a home");
        let mut s = app::settings::Settings::read(&h).expect("reads");
        s.put_write(test.chain_id, test.registry_address(), test.from_block, vec!["http://127.0.0.1:9".into()]);
        s.testing = true;
        s.write(&h).expect("an old test home: Sepolia alone");
    }
    let dead = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        format!("http://{}", l.local_addr().expect("addr"))
    };
    app::own::set_row_nodes(OP_SEPOLIA, Some(vec![dead.clone()]));
    app::own::set_row_nodes(BASE_SEPOLIA, Some(vec![dead]));
    let mut shell = opened_test_home(&dir);
    assert!(filled(&mut shell), "opening a test home missing OP Sepolia reads it in the background");
    assert_eq!(set_of(&shell.settings), vec![(11_155_111, Standing::Write)], "no node answers: nothing saved this time");
    assert!(shell.faults.is_empty(), "and nothing said: {:?}", shell.faults.iter().map(|f| f.said()).collect::<Vec<_>>());
    drop(shell);
    let node = table_contracts("0xaa37dc", OP_SEPOLIA);
    let base = table_contracts("0x14a34", BASE_SEPOLIA);
    app::own::set_row_nodes(OP_SEPOLIA, Some(vec![node.url.clone()]));
    app::own::set_row_nodes(BASE_SEPOLIA, Some(vec![base.url.clone()]));
    let mut shell = opened_test_home(&dir);
    assert!(filled(&mut shell), "read again on the next opening");
    assert_eq!(set_of(&shell.settings), vec![(11_155_111, Standing::Write), (OP_SEPOLIA, Standing::Watch), (BASE_SEPOLIA, Standing::Watch)], "the three pass: OP Sepolia and Base Sepolia watched; victim: a test home from before missing Base Sepolia");
    assert_eq!(shell.settings.chain(OP_SEPOLIA).map(|c| c.nodes.clone()), Some(vec![node.url.clone()]));
    drop(shell);
    let mut shell = opened_test_home(&dir);
    assert!(!filled(&mut shell), "filled once: no read again");
    assert_eq!(set_of(&shell.settings), vec![(11_155_111, Standing::Write), (OP_SEPOLIA, Standing::Watch), (BASE_SEPOLIA, Standing::Watch)], "and no second row");
    drop(shell);
    let local = dir.join("local");
    {
        let h = app::home::Home::open_or_create(&local).expect("a home");
        let mut s = app::settings::Settings::read(&h).expect("reads");
        s.put_write(31_337, test.registry_address(), 0, vec!["http://127.0.0.1:9".into()]);
        s.testing = true;
        s.write(&h).expect("a test home a driver moved onto a local chain");
    }
    let mut shell = opened_test_home(&local);
    assert!(!filled(&mut shell), "only a test home writing to Sepolia is filled; victim: a driver's run on a local chain reading the public OP Sepolia nodes");
    assert_eq!(set_of(&shell.settings), vec![(31_337, Standing::Write)]);
    drop(shell);
    app::own::set_row_nodes(OP_SEPOLIA, None);
    app::own::set_row_nodes(BASE_SEPOLIA, None);
    let _ = std::fs::remove_dir_all(&dir);
}

fn twin() -> Node {
    node(|m, body| match m {
        "eth_getCode" => {
            let at = first_param(body).to_ascii_lowercase();
            let code = if at == hex(&REG) {
                REGISTRY_CODE.trim()
            } else if at == hex(&REV) {
                REVOCATION_CODE.trim()
            } else if at == hex(&BOOK) {
                BOOK_CODE.trim()
            } else {
                "0x"
            };
            Reply::Result(format!("\"{code}\""))
        }
        _ => chain(m, body, PLENTY),
    })
}

fn imported_watching(label: &str, n: &Node) -> app::shell::Shell {
    vault_open();
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let form = app::action::ImportForm::Words("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about".to_string().into());
    let got = app::action::apply_settled(&mut shell, Action::ImportIdentity { form, seat: app::roles::Role::Author, label: label.into(), network: app::deploy::CUSTOM.into() });
    assert!(!matches!(got, Applied::Trouble(_)), "imported: {got:?}");
    assert!(shell.home.is_some(), "the imported identity's home is open");
    assert_eq!(shell.unfetched, Some(app::restorex::State::Unfetched), "an import is marked until its tail is checked");
    assert!(shell.settings.write_chain().is_none(), "a network of its own: no chain yet");
    assert_eq!(apply(&mut shell, add("31337", &n.url, &hex(&REG))), Applied::Started(Kind::ChainCheck));
    assert!(checked(&mut shell).iter().all(|(_, x)| x.passed()), "the three pass");
    assert_eq!(shell.settings.chain(31337).map(|c| c.standing), Some(Standing::Watch), "added to watch");
    shell
}

fn home_of(shell: &app::shell::Shell) -> app::home::Home {
    app::home::Home::bare(shell.home.as_ref().map(|h| h.root().to_path_buf()).expect("a home"))
}

fn moved_and_still_marked(shell: &app::shell::Shell) {
    let home = home_of(shell);
    assert_eq!(shell.settings.write_chain().map(|w| w.chain_id), Some(31337), "the chain added is the one written to");
    assert_eq!(app::settings::Settings::read(&home).expect("reads").write_chain().map(|w| w.chain_id), Some(31337), "and so on disk");
    assert_eq!(app::restorex::read(&home).ok().flatten(), Some(app::restorex::State::Unfetched), "the mark stays until the tail is checked");
    assert_eq!(shell.may_write_entries().err().and_then(|f| f.which()), Some(app::fault::Known::LedgerNotFetched), "entries still wait for the tail");
    assert!(shell.tasks.in_flight(Kind::Fetch), "the tail is asked on the chain now written to");
}

#[test]
fn an_identity_imported_on_a_network_of_its_own_moves_to_the_chain_it_added_and_writes_once_its_tail_is_checked() {
    if super::alone_in(module_path!(), "an_identity_imported_on_a_network_of_its_own_moves_to_the_chain_it_added_and_writes_once_its_tail_is_checked") {
        return;
    }
    let n = twin();
    let mut shell = imported_watching("自定导入", &n);
    let moved = apply(&mut shell, Action::MoveChain { chain: "31337".into() });
    assert_eq!(moved, Applied::Moved { queued: 0 }, "moved to the chain it added");
    moved_and_still_marked(&shell);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let got = loop {
        if let Some(o) = shell.drain().into_iter().find(|o| o.kind == Kind::Fetch) {
            break o.result;
        }
        assert!(std::time::Instant::now() < until, "the tail landed");
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    assert!(matches!(got, Ok(app::task::Done::TailChecked { .. })), "{got:?}");
    assert_eq!(shell.unfetched, None, "no anchor on the chain and an empty ledger: the mark is lifted");
    assert_eq!(app::restorex::read(&home_of(&shell)).ok().flatten(), None, "and off the disk");
    let wrote = app::action::apply_settled(&mut shell, Action::Genesis { statement: "after the tail".into() });
    assert!(matches!(wrote, Applied::Genesised { .. }), "{wrote:?}");
}

#[test]
fn the_door_moves_an_imported_identity_to_the_chain_it_added_as_the_window_does() {
    if super::alone_in(module_path!(), "the_door_moves_an_imported_identity_to_the_chain_it_added_as_the_window_does") {
        return;
    }
    let n = twin();
    let mut shell = imported_watching("经门导入", &n);
    let q = zikaron_glue::door::Request { verb: "chain-move".into(), home: String::new(), args: vec![("chain".into(), "31337".into())] };
    let act = match app::door::turn_of(&shell, &q).expect("the door reads it") {
        app::door::Turn::Act(a) => a,
        _ => panic!("chain-move is an action"),
    };
    let (tx, rx) = std::sync::mpsc::channel();
    shell.door_act(tx, act);
    let reply = rx.recv_timeout(std::time::Duration::from_secs(10)).expect("answered");
    assert!(!matches!(reply, zikaron_glue::door::Reply::Refused { .. } | zikaron_glue::door::Reply::RuleRefused { .. }), "{reply:?}");
    moved_and_still_marked(&shell);
}

#[test]
fn the_network_menu_closed_names_the_test_network_while_test_mode_is_on() {
    use app::lang::{t, Key};
    use app::own::NetPick;
    assert_eq!(NetPick::Main.shown(), [Key::DeployMainnet, Key::ChainOpMainnet, Key::ChainBase].map(t).join("/"), "guards the first row naming the three preset chains it lays, the writing one first; victim: one who picks it not knowing two more are watched");
    assert_eq!(NetPick::Custom.shown(), t(Key::U3Custom));
    let test = NetPick::of_name(NetPick::Test.name());
    assert!(test == NetPick::Test, "test mode on");
    assert_ne!(test.shown(), NetPick::Main.shown(), "test mode on: the menu does not name the main network");
    assert_eq!(app::deploy::test_row().map(|d| t(d.label).to_string()), Some(test.shown()), "it names the network test mode writes to");
}

#[test]
fn a_preset_node_written_another_way_is_the_preset_node_for_its_log_index() {
    let d = app::deploy::KNOWN.iter().find(|d| !d.log_indexes.is_empty() && d.nodes.iter().any(|n| n.starts_with("https://"))).expect("a preset row with a log index");
    let node = d.nodes.iter().find(|n| n.starts_with("https://")).expect("an https node");
    let rest = node.trim_start_matches("https://");
    let (host, path) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    for written in [format!("https://{}{path}", host.to_ascii_uppercase()), format!("https://{host}:443{path}")] {
        let mut c = zikaron_seal::ground::Chain::new(d.chain_id, zikaron_seal::ground::Standing::Watch, d.registry_address().0, d.from_block);
        c.nodes = vec![written.clone()];
        assert!(app::own::seed_log_indexes(&mut c), "{written}: an old home opened gets the preset log index node row");
        let url = d.log_indexes[0];
        assert!(c.log_indexes.iter().any(|u| u == url), "{written}: {:?}", c.log_indexes);
        assert!(app::chainx::log_index_in_use(&c, url), "{written}: listed as in use, as reads use it; victim: one told the log index node is unused while it is used");
    }
}

#[test]
fn base_is_added_from_its_preset_once_its_three_contracts_pass() {
    let (mut shell, dir) = shell_with_home("preset-base");
    shell.commit_settings(|s| s.put_write(1, app::key::Address(REG), 0, vec!["http://127.0.0.1:1".into()])).expect("a main home");
    let base = app::deploy::named("base").expect("Base is a row");
    assert_eq!((base.chain_id, base.kind), (8_453, app::deploy::Kind::Preset));
    let node = table_contracts("0x2105", base.chain_id);
    let cells = app::own::preset_cells(base);
    let add = Action::AddChain { name: cells[0].clone(), chain: cells[1].clone(), from_block: cells[2].clone(), nodes: node.url.clone(), rest: cells[4].clone(), log_indexes: cells[5].clone(), index_cleared: false, registry: cells[6].clone(), revocations: cells[7].clone(), book: cells[8].clone() };
    assert!(!matches!(apply(&mut shell, add), Applied::Trouble(_)));
    let each = checked(&mut shell);
    assert_eq!(each.len(), 3, "the three contracts checked");
    let c = shell.settings.chain(base.chain_id).cloned().expect("Base added; victim: one who picks Base and gets nothing");
    assert_eq!((c.standing, c.registry, c.from_block, c.revocations, c.book), (Standing::Watch, base.registry_address().0, 52_140_621, zikaron_anchor::revoke::at(base.chain_id), zikaron_anchor::book::at(base.chain_id)));
    let _ = std::fs::remove_dir_all(&dir);
}

fn chain_that_answers_a_tail() -> Node {
    node(move |m, body| match m {
        "eth_chainId" => Reply::Result("\"0x7a69\"".into()),
        "eth_blockNumber" => Reply::Result("\"0x10\"".into()),
        "eth_getBlockByNumber" => Reply::Result(format!("{{\"number\":\"0x10\",\"hash\":\"0x{}\",\"timestamp\":\"0x66e00000\",\"baseFeePerGas\":\"0x1\"}}", "ab".repeat(32))),
        "eth_getLogs" => Reply::Result("[]".into()),
        "eth_getCode" => {
            let at = first_param(body).to_ascii_lowercase();
            let code = if at == hex(&REG) {
                REGISTRY_CODE.trim()
            } else if at == hex(&REV) {
                REVOCATION_CODE.trim()
            } else if at == hex(&BOOK) {
                BOOK_CODE.trim()
            } else {
                "0x"
            };
            Reply::Result(format!("\"{code}\""))
        }
        _ => Reply::Result("null".into()),
    })
}

fn settled_all(shell: &mut app::shell::Shell) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        shell.drain();
        if shell.tasks.flying().is_empty() || std::time::Instant::now() > until {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

fn dead_rows() -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let dead = format!("http://{}", l.local_addr().expect("addr"));
    drop(l);
    for r in app::deploy::KNOWN.iter() {
        app::own::set_row_nodes(r.chain_id, Some(vec![dead.clone()]));
    }
    dead
}

fn imported(form: &str) -> app::shell::Shell {
    super::vault_open();
    let _ = dead_rows();
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let kept = std::env::temp_dir().join(format!("zk-imported-move-{form}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&kept);
    std::fs::create_dir_all(&kept).expect("a folder for the key files");
    let made = match form {
        "key" => app::action::ImportForm::PrivateKey { key: format!("0x{}", "5c".repeat(32)).into(), keyfile: Some(app::action::KeyFileOut { password: "k3y-file-pass".to_string().into(), again: "k3y-file-pass".to_string().into(), dir: kept.display().to_string() }) },
        "keystore" => {
            let secret = app::key::Secret::take([0x5d; 32]).expect("a key");
            let ks = app::keystore::encrypt(&secret, "k3ystore-pass", app::keystore::Params::light(), 0).expect("a keystore");
            let p = kept.join(&ks.file_name);
            std::fs::write(&p, &ks.json).expect("the keystore laid");
            app::action::ImportForm::Keystore { path: p.display().to_string(), password: "k3ystore-pass".to_string().into() }
        }
        _ => app::action::ImportForm::Words("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about".to_string().into()),
    };
    let network = app::machine::pick(&shell.machine);
    let got = apply(&mut shell, Action::ImportIdentity { form: made, seat: app::roles::Role::Author, label: String::new(), network });
    assert!(!matches!(got, Applied::Trouble(_)), "{form}: {got:?}");
    settled_all(&mut shell);
    shell
}

fn moved_to_a_chain_of_ones_own(form: &str) {
    let mut shell = imported(form);
    let had = shell.settings.write_chain().map(|c| c.chain_id);
    let root = shell.home.as_ref().map(|h| h.root().to_path_buf()).expect("a home open");
    let ledger_built = app::home::Home::bare(root.clone()).dir(app::home::Slot::Ledger).is_dir();
    let good = chain_that_answers_a_tail();
    assert_eq!(apply(&mut shell, add("31337", &good.url, &hex(&REG))), Applied::Started(Kind::ChainCheck), "{form}");
    assert!(checked(&mut shell).iter().all(|(_, x)| x.passed()), "{form}");
    assert!(shell.settings.chain(31337).is_some_and(|c| c.standing == Standing::Watch), "{form}: added as a watched chain");
    let moved = apply(&mut shell, Action::MoveChain { chain: "31337".into() });
    assert!(!matches!(moved, Applied::Trouble(_)), "{form} (writing chain before: {had:?}, ledger folder there: {ledger_built}): {moved:?}");
    assert_eq!(shell.settings.write_chain().map(|c| c.chain_id), Some(31337), "{form}");
    settled_all(&mut shell);
    let on_disk = app::restorex::read(&app::home::Home::bare(root)).expect("the mark reads");
    assert_eq!(on_disk, None, "{form}: the tail checked on the new chain takes the mark off");
    assert_eq!(shell.unfetched, on_disk, "{form}: the window reads the mark the disk holds");
    let genesis = apply(&mut shell, Action::Genesis { statement: "a ledger after the move".into() });
    assert!(!matches!(genesis, Applied::Trouble(_)), "{form}: written without opening the home again: {genesis:?}");
}

#[test]
fn an_imported_private_key_moves_to_a_chain_of_its_own_before_its_ledger_is_built() {
    if super::alone_in(module_path!(), "an_imported_private_key_moves_to_a_chain_of_its_own_before_its_ledger_is_built") {
        return;
    }
    moved_to_a_chain_of_ones_own("key");
}

#[test]
fn an_imported_keystore_moves_to_a_chain_of_its_own_before_its_ledger_is_built() {
    if super::alone_in(module_path!(), "an_imported_keystore_moves_to_a_chain_of_its_own_before_its_ledger_is_built") {
        return;
    }
    moved_to_a_chain_of_ones_own("keystore");
}

#[test]
fn imported_words_move_to_a_chain_of_their_own_and_write_once_the_tail_checks() {
    if super::alone_in(module_path!(), "imported_words_move_to_a_chain_of_their_own_and_write_once_the_tail_checks") {
        return;
    }
    moved_to_a_chain_of_ones_own("words");
}

#[test]
fn a_ledger_there_but_unreadable_still_refuses_the_move() {
    let (mut shell, dir) = shell_with_home("ledger-unread");
    shell.commit_settings(|s| s.put_write(1, app::key::Address([0x36; 20]), 0, vec!["http://127.0.0.1:1".into()])).expect("a writing chain");
    let home = app::home::Home::bare(dir.clone());
    let at = home.dir(app::home::Slot::Ledger);
    let _ = std::fs::remove_dir_all(&at);
    std::fs::write(&at, b"not a folder").expect("the ledger laid as a file");
    let good = chain_that_answers_a_tail();
    assert_eq!(apply(&mut shell, add("31337", &good.url, &hex(&REG))), Applied::Started(Kind::ChainCheck));
    assert!(checked(&mut shell).iter().all(|(_, x)| x.passed()));
    let refused = apply(&mut shell, Action::MoveChain { chain: "31337".into() });
    assert!(matches!(refused, Applied::Trouble(_)), "a ledger that does not read is not taken for one with no entries: {refused:?}");
    assert_eq!(shell.settings.write_chain().map(|c| c.chain_id), Some(1), "the writing chain stays");
    let _ = std::fs::remove_dir_all(&dir);
}

fn main_home_watching_op_sepolia_by_its_own_node(name: &str, row: &str) -> (app::shell::Shell, std::path::PathBuf, Node) {
    let (mut shell, dir) = shell_with_home(name);
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: row.into() }), Applied::NetworkChosen { .. }));
    let node = table_contracts("0xaa37dc", OP_SEPOLIA);
    let at = |k: app::own::Contract| k.table(OP_SEPOLIA).map(|a| a.hex()).unwrap_or_default();
    let cells = Action::AddChain { name: String::new(), chain: OP_SEPOLIA.to_string(), from_block: "52436763".into(), nodes: node.url.clone(), rest: String::new(), log_indexes: String::new(), index_cleared: false, registry: at(app::own::Contract::Registry), revocations: at(app::own::Contract::Revocations), book: at(app::own::Contract::Book) };
    assert_eq!(apply(&mut shell, cells), Applied::Started(Kind::ChainCheck));
    assert!(checked(&mut shell).iter().all(|(_, x)| x.passed()), "the three pass");
    assert_eq!(shell.settings.chain(OP_SEPOLIA).map(|c| c.nodes.clone()), Some(vec![node.url.clone()]), "watched by its own node");
    (shell, dir, node)
}

fn nodes_of(s: &app::settings::Settings, chain: u64) -> Option<Vec<String>> {
    s.chain(chain).filter(|c| c.standing == Standing::Watch).map(|c| c.nodes.clone())
}

#[test]
fn a_home_with_no_ledger_choosing_the_main_row_keeps_a_chain_beside_it_the_owner_added_with_its_own_node() {
    let (mut shell, dir, node) = main_home_watching_op_sepolia_by_its_own_node("kept-beside", "op-mainnet");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }));
    assert_eq!(nodes_of(&shell.settings, OP_SEPOLIA), Some(vec![node.url.clone()]), "victim: one who added OP Sepolia to watch and loses it on choosing the main row");
    let on_disk = app::settings::Settings::read(shell.home.as_ref().expect("home")).expect("reads");
    assert_eq!(nodes_of(&on_disk, OP_SEPOLIA), Some(vec![node.url.clone()]), "and on disk");
    let mut set = set_of(&on_disk);
    set.sort();
    assert_eq!(set, vec![(1, Standing::Write), (10, Standing::Watch), (8_453, Standing::Watch), (OP_SEPOLIA, Standing::Watch)], "the main row's three laid beside it");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_home_with_no_ledger_keeps_the_nodes_its_owner_gave_a_preset_beside_the_main_row_through_another_row() {
    let (mut shell, dir) = shell_with_home("kept-preset-nodes");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }));
    let own = "http://127.0.0.1:9".to_string();
    assert!(matches!(apply(&mut shell, Action::SetEndpoints { specs: format!("10={own}") }), Applied::Endpoints(_)));
    assert_eq!(nodes_of(&shell.settings, 10), Some(vec![own.clone()]));
    let base = nodes_of(&shell.settings, 8_453).expect("Base laid");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: "base".into() }), Applied::NetworkChosen { .. }));
    assert_eq!(nodes_of(&shell.settings, 10), Some(vec![own.clone()]), "victim: one whose own node for OP Mainnet goes on choosing another row");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }));
    assert_eq!(nodes_of(&shell.settings, 10), Some(vec![own.clone()]), "and is not put back to the preset's on coming back");
    assert_eq!(nodes_of(&shell.settings, 8_453), Some(base), "Base laid again as the preset's");
    let on_disk = app::settings::Settings::read(shell.home.as_ref().expect("home")).expect("reads");
    assert_eq!(nodes_of(&on_disk, 10), Some(vec![own]), "and on disk");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_first_chain_of_ones_own_keeps_a_chain_beside_the_row_the_owner_added_and_lets_the_untouched_presets_go() {
    let (mut shell, dir, node) = main_home_watching_op_sepolia_by_its_own_node("kept-beside-custom", app::deploy::DEFAULT);
    let good = contracts(BOOK_CODE);
    let choose = Action::ChooseChain { name: "私链".into(), chain: "31337".into(), from_block: "3".into(), nodes: good.url.clone(), rest: String::new(), log_indexes: String::new(), index_cleared: false, registry: hex(&REG), revocations: hex(&REV), book: hex(&BOOK) };
    assert_eq!(apply(&mut shell, choose), Applied::Started(Kind::ChainCheck));
    assert!(checked(&mut shell).iter().all(|(_, x)| x.passed()));
    assert_eq!(shell.settings.chain_id(), Some(31337));
    assert_eq!(nodes_of(&shell.settings, OP_SEPOLIA), Some(vec![node.url.clone()]), "victim: one who added OP Sepolia to watch and loses it on writing to a chain of their own");
    assert!(shell.settings.chain(10).is_none() && shell.settings.chain(8_453).is_none(), "the presets laid and untouched go with the row");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_home_already_in_test_mode_choosing_the_test_row_again_moves_nothing() {
    if super::alone_in(module_path!(), "a_home_already_in_test_mode_choosing_the_test_row_again_moves_nothing") {
        return;
    }
    let (mut shell, dir) = shell_with_home("test-again");
    let test = app::deploy::test_row().expect("the test row");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: test.name.into() }), Applied::NetworkChosen { .. }));
    shell.commit_settings(|s| s.put_chain(Chain::new(31_337, Standing::Watch, [0x22; 20], 0))).expect("a chain of its own, as test mode lets it");
    let before = shell.settings.clone();
    for name in [test.name, "op-sepolia"] {
        let got = apply(&mut shell, Action::ChooseNetwork { name: name.into() });
        assert!(matches!(got, Applied::NetworkChosen { filled: true, .. }), "{name}: victim: one who walks the setup again before opening a ledger and is told to remove the chain test mode just let them add: {got:?}");
        assert!(shell.settings.chains == before.chains && shell.settings.test_mode(), "{name}: nothing moves");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

const OP_MAINNET: u64 = 10;

fn refused_the_test_row_until_removed(shell: &mut app::shell::Shell, own: &str) {
    let test = app::deploy::test_row().expect("the test row");
    let (before, machine_before) = (shell.settings.clone(), app::machine::read().ok().and_then(|m| m.network));
    assert_eq!(nodes_of(&shell.settings, OP_MAINNET), Some(vec![own.to_string()]), "watched by its owner's node");
    assert_eq!(refused(apply(shell, Action::ChooseNetwork { name: test.name.into() })), "TEST_MODE_WATCHING", "victim: one in test mode who takes every chain there for a test chain, while OP Mainnet is read beside them");
    assert!(shell.settings.chains == before.chains && !shell.settings.test_mode(), "nothing moves");
    assert_eq!(app::machine::read().ok().and_then(|m| m.network), machine_before, "the machine's choice neither");
    assert!(matches!(apply(shell, Action::RemoveChain { chain: OP_MAINNET.to_string() }), Applied::ChainRemoved { .. }));
    assert!(matches!(apply(shell, Action::ChooseNetwork { name: test.name.into() }), Applied::NetworkChosen { .. }), "removed first, then taken");
    let mut set = set_of(&shell.settings);
    set.sort();
    assert_eq!(set, vec![(BASE_SEPOLIA, Standing::Watch), (test.chain_id, Standing::Write), (OP_SEPOLIA, Standing::Watch)]);
}

#[test]
fn a_home_with_no_ledger_watching_op_mainnet_by_its_owners_node_is_refused_the_test_row() {
    if super::alone_in(module_path!(), "a_home_with_no_ledger_watching_op_mainnet_by_its_owners_node_is_refused_the_test_row") {
        return;
    }
    let (mut shell, dir) = shell_with_home("own-op-test");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: "base".into() }), Applied::NetworkChosen { .. }));
    let node = table_contracts("0xa", OP_MAINNET);
    let at = |k: app::own::Contract| k.table(OP_MAINNET).map(|a| a.hex()).unwrap_or_default();
    let cells = Action::AddChain { name: String::new(), chain: OP_MAINNET.to_string(), from_block: "1".into(), nodes: node.url.clone(), rest: String::new(), log_indexes: String::new(), index_cleared: false, registry: at(app::own::Contract::Registry), revocations: at(app::own::Contract::Revocations), book: at(app::own::Contract::Book) };
    assert_eq!(apply(&mut shell, cells), Applied::Started(Kind::ChainCheck));
    assert!(checked(&mut shell).iter().all(|(_, x)| x.passed()), "the three pass");
    refused_the_test_row_until_removed(&mut shell, &node.url);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_home_with_no_ledger_whose_owner_gave_the_presets_op_mainnet_a_node_is_refused_the_test_row() {
    if super::alone_in(module_path!(), "a_home_with_no_ledger_whose_owner_gave_the_presets_op_mainnet_a_node_is_refused_the_test_row") {
        return;
    }
    let (mut shell, dir) = shell_with_home("preset-own-node-test");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }));
    let own = "http://127.0.0.1:9";
    assert!(matches!(apply(&mut shell, Action::SetEndpoints { specs: format!("{OP_MAINNET}={own}") }), Applied::Endpoints(_)));
    refused_the_test_row_until_removed(&mut shell, own);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_home_with_no_ledger_watching_op_sepolia_by_its_owners_node_takes_the_test_row_and_keeps_the_node() {
    let (mut shell, dir, node) = main_home_watching_op_sepolia_by_its_own_node("own-op-sepolia-test", app::deploy::DEFAULT);
    let test = app::deploy::test_row().expect("the test row");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: test.name.into() }), Applied::NetworkChosen { .. }));
    let mut set = set_of(&shell.settings);
    set.sort();
    assert_eq!(set, vec![(BASE_SEPOLIA, Standing::Watch), (test.chain_id, Standing::Write), (OP_SEPOLIA, Standing::Watch)], "the main presets, untouched, go");
    assert_eq!(nodes_of(&shell.settings, OP_SEPOLIA), Some(vec![node.url.clone()]));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_home_with_no_ledger_watching_sepolia_takes_the_test_row_with_sepolia_its_writing_chain() {
    let (mut shell, dir) = shell_with_home("watch-sepolia-test");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }));
    let test = app::deploy::test_row().expect("the test row");
    shell.commit_settings(|s| s.put_chain(app::own::row_watch(test))).expect("Sepolia watched");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: test.name.into() }), Applied::NetworkChosen { .. }), "victim: one watching Sepolia refused the test row whose writing chain it is");
    assert!(shell.settings.test_mode() && shell.settings.chain_id() == Some(test.chain_id));
    let mut set = set_of(&shell.settings);
    set.sort();
    assert_eq!(set, vec![(BASE_SEPOLIA, Standing::Watch), (test.chain_id, Standing::Write), (OP_SEPOLIA, Standing::Watch)], "the watched row turned writing, no second row");
    let _ = std::fs::remove_dir_all(&dir);
}

const OWN_PUBLIC: &str = "https://own.example";

fn index_cells(nodes: &str, index: Option<&str>) -> (&'static app::deploy::Deployment, Vec<String>) {
    use app::chainpages as cp;
    let row = app::deploy::of_kind(app::deploy::Kind::Preset).find(|d| !d.log_indexes.is_empty()).expect("a preset row with a log index");
    let mut cells = app::own::preset_cells(row);
    cells[cp::NODES] = nodes.to_string();
    cells[cp::INDEXES] = index.map_or_else(|| app::own::index_prefilled(&cells), str::to_string);
    (row, cells)
}

fn index_landed(shell: &mut app::shell::Shell, cells: &[String]) -> (Chain, String) {
    use app::chainpages as cp;
    let c = |i: usize| cells[i].as_str();
    let record = app::action::record_of(&app::action::Cells { name: c(cp::NAME), chain: c(cp::CHAIN), from_block: c(cp::FROM), nodes: c(cp::NODES), rest: c(cp::REST), log_indexes: c(cp::INDEXES), registry: c(cp::CONTRACTS), revocations: c(cp::CONTRACTS + 1), book: c(cp::CONTRACTS + 2) }).expect("the cells read");
    let passed: app::own::Verdicts = app::own::Contract::ALL.iter().map(|k| (*k, zikaron_send::fingerprint::Checked::Pass(1))).collect();
    let then = app::action::Then::Watch;
    assert!(app::action::chain_checked(shell, cells, &record, &passed, then));
    let answer = match app::cli_local::landed_here(shell, &Ok(app::task::Done::ChainChecked { cells: cells.to_vec(), record: record.clone(), verdicts: passed, then })) {
        Some(zikaron_glue::door::Reply::Done { answer }) => answer,
        other => panic!("{other:?}"),
    };
    (shell.settings.chain(record.chain_id).cloned().expect("added"), answer)
}

#[test]
fn a_known_chain_added_on_a_public_node_takes_its_log_index_in_sight_and_one_cleared_is_not_put_back() {
    let (row, _) = index_cells(OWN_PUBLIC, None);
    let given = row.log_indexes[0];
    let said = |u: &str| format!("\"logIndexes\":[\"{}\"]", zikaron_net::sayable(u));
    let forms: [(&str, &str, Option<&str>, Vec<String>, String); 6] = [
        ("the owner's own public node", OWN_PUBLIC, None, vec![given.to_string()], said(given)),
        ("a public node beside one on this machine", "http://127.0.0.1:8545 https://own.example", None, vec![given.to_string()], said(given)),
        ("a node on this machine", "http://127.0.0.1:8545", None, Vec::new(), "\"logIndexes\":[]".to_string()),
        ("a node on a private network", "http://192.168.1.7:8545", None, Vec::new(), "\"logIndexes\":[]".to_string()),
        ("the cell cleared", OWN_PUBLIC, Some(""), Vec::new(), "\"logIndexes\":[]".to_string()),
        ("one of the owner's in its place", OWN_PUBLIC, Some("https://logs.mine.example/x"), vec!["https://logs.mine.example/x".to_string()], said("https://logs.mine.example/x")),
    ];
    for (i, (form, nodes, index, want, words)) in forms.into_iter().enumerate() {
        let (mut shell, dir) = shell_with_home(&format!("index-default-{i}"));
        let (_, cells) = index_cells(nodes, index);
        let (kept, answer) = index_landed(&mut shell, &cells);
        assert_eq!(kept.log_indexes, want, "{form}; victim: one whose node refuses a wide log read, and one on a local fork whose logs would come from the real chain");
        assert!(kept.log_indexes.iter().all(|u| app::chainx::log_index_in_use(&kept, u)), "{form}: read as listed");
        assert!(answer.contains(&words), "{form}: the command line names the log index taken; victim: one who learns nowhere that a third party is asked: {answer}");
        let mut opened = app::settings::Settings::read(shell.home.as_ref().expect("a home")).expect("reads").chain(row.chain_id).cloned().expect("on disk");
        if nodes.contains("https://") {
            assert!(!app::own::seed_log_indexes(&mut opened) && opened.log_indexes == want, "{form}: nothing put back at the next opening; victim: one whose removal is undone behind their back");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    let (_, cells) = index_cells(OWN_PUBLIC, Some("not a node"));
    let (mut shell, dir) = shell_with_home("index-default-bad");
    let c = |i: usize| cells[i].clone();
    use app::chainpages as cp;
    let add = Action::AddChain { name: c(cp::NAME), chain: c(cp::CHAIN), from_block: c(cp::FROM), nodes: c(cp::NODES), rest: c(cp::REST), log_indexes: c(cp::INDEXES), index_cleared: false, registry: c(cp::CONTRACTS), revocations: c(cp::CONTRACTS + 1), book: c(cp::CONTRACTS + 2) };
    assert_eq!(refused(apply(&mut shell, add)), "SETTINGS_SHAPE", "an index that is no address is refused by name, nothing asked");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_add_network_card_shows_the_log_index_filled_in_follows_the_nodes_typed_and_leaves_one_cleared_alone() {
    use app::chainpages as cp;
    use app::lang::{t, Key};
    use app::window::Walk;
    let (shell, dir) = shell_with_home("index-card");
    let (row, mut cells) = index_cells(OWN_PUBLIC, None);
    let given = row.log_indexes[0].to_string();
    let home = app::own::prefilled(app::own::Contract::Registry, "");
    cells[cp::CHAIN] = "12345".into();
    for (i, k) in app::own::Contract::ALL.iter().enumerate() {
        cells[cp::CONTRACTS + i] = app::own::prefilled(*k, "12345");
    }
    cells[cp::INDEXES] = app::own::index_prefilled(&cells);
    assert!(cells[cp::INDEXES].is_empty() && cells[cp::CONTRACTS] == home, "a chain off the table has none to fill in");
    let retype = |from: &str, to: &str| Walk::Retype(from.to_string(), to.to_string());
    let ctx = zikaron_ui::egui::Context::default();
    zikaron_ui::skin::dress(&ctx);
    let steps = [
        Walk::Press(t(Key::ChainAddNetwork).to_string()),
        Walk::Press(t(Key::U3Custom).to_string()),
        Walk::Cells(cells),
        retype("12345", &row.chain_id.to_string()),
        retype(OWN_PUBLIC, "http://127.0.0.1:8545"),
        retype("http://127.0.0.1:8545", "https://two.example"),
        retype(&given, ""),
        retype("https://two.example", "https://three.example"),
    ];
    let (_, said) = app::window::probe_walk(&ctx, shell, app::nav::Place::Settings(app::nav::Section::Network), None, &steps, 1100.0, 900.0);
    let shows = |i: usize| said[i].contains(&given);
    let has = |i: usize, w: &str| said[i].iter().any(|x| x == w);
    assert!(shows(0) && has(0, t(Key::NetLogIndexTitle)), "a preset opens with its log index in sight: {:?}", said[0]);
    assert!(!shows(2), "a chain off the table shows none");
    assert!(has(3, &row.chain_id.to_string()) && shows(3), "the chain id of a known chain typed fills it in; victim: one never told a log index is used: {:?}", said[3]);
    assert!(has(4, "http://127.0.0.1:8545") && !shows(4), "nodes on this machine alone take it away: {:?}", said[4]);
    assert!(has(5, "https://two.example") && shows(5), "a public node brings it back");
    assert!(!shows(6), "it can be cleared");
    assert!(has(7, "https://three.example") && !shows(7), "one cleared is not filled in again by the next edit; victim: one who cleared it and finds it kept: {:?}", said[7]);
    let _ = std::fs::remove_dir_all(&dir);
}

const OWN_INDEX: &str = "https://logs.mine.example/x";

#[derive(Clone, Copy, Debug)]
enum WayIn {
    Card,
    FirstRun,
}

fn index_home(name: &str, way: WayIn) -> (app::shell::Shell, std::path::PathBuf) {
    let (mut shell, dir) = shell_with_home(name);
    if let WayIn::FirstRun = way {
        super::seated(&mut shell, &dir);
        shell.seat_identities(Some(app::register::view().expect("the register")));
    }
    (shell, dir)
}

fn index_walked(shell: app::shell::Shell, way: WayIn, cells: Option<&[String]>, typed: &[(String, String)], near: &Node) -> (app::shell::Shell, Vec<Vec<String>>) {
    use app::lang::{t, Key};
    use app::window::Walk;
    let press = |k: Key| Walk::Press(t(k).to_string());
    let (place, wizard, mut steps) = match way {
        WayIn::Card => (app::nav::Place::Settings(app::nav::Section::Network), None, vec![press(Key::ChainAddNetwork), press(Key::U3Custom)]),
        WayIn::FirstRun => (app::nav::Place::Home, Some(app::nav::Step::Network), vec![press(Key::U3Custom), press(Key::WizardNext)]),
    };
    steps.extend(cells.map(|c| match way {
        WayIn::Card => Walk::Cells(c.to_vec()),
        WayIn::FirstRun => Walk::WizCells(c.to_vec()),
    }));
    steps.extend(typed.iter().map(|(from, to)| Walk::Retype(from.clone(), to.clone())));
    steps.extend([Walk::Retype(OWN_PUBLIC.into(), near.url.clone()), press(Key::WizardNext), Walk::Land(Kind::ChainCheck)]);
    let ctx = zikaron_ui::egui::Context::default();
    zikaron_ui::skin::dress(&ctx);
    app::window::probe_walk(&ctx, shell, place, wizard, &steps, 1100.0, 900.0)
}

fn public_again(shell: &mut app::shell::Shell, chain: u64) -> Vec<String> {
    let set = apply(shell, Action::SetEndpoints { specs: format!("{chain}={OWN_PUBLIC}") });
    assert!(!matches!(set, Applied::Trouble(_)), "{set:?}");
    let mut c = app::settings::Settings::read(shell.home.as_ref().expect("a home")).expect("reads").chain(chain).cloned().expect("on disk");
    app::own::seed_log_indexes(&mut c);
    c.log_indexes
}

fn near_node(row: &app::deploy::Deployment) -> Node {
    table_contracts(Box::leak(format!("0x{:x}", row.chain_id).into_boxed_str()), row.chain_id)
}

#[test]
fn a_preset_log_index_kept_beside_ones_own_is_idle_on_a_node_of_this_machine_whichever_way_the_chain_came_in() {
    if super::alone_in(module_path!(), "a_preset_log_index_kept_beside_ones_own_is_idle_on_a_node_of_this_machine_whichever_way_the_chain_came_in") {
        return;
    }
    let (row, cells) = index_cells(OWN_PUBLIC, None);
    let given = row.log_indexes[0].to_string();
    let near = near_node(row);
    let both = vec![given.clone(), OWN_INDEX.to_string()];
    let asked = |shell: &app::shell::Shell| app::chainx::log_indexes_of(&shell.settings).into_iter().map(|(_, u)| u).collect::<Vec<_>>();
    for way in [WayIn::FirstRun, WayIn::Card] {
        let (shell, dir) = index_home(&format!("index-near-{way:?}"), way);
        let (shell, said) = index_walked(shell, way, Some(&cells), &[(given.clone(), both.join(" "))], &near);
        let kept = shell.settings.chain(row.chain_id).cloned().unwrap_or_else(|| panic!("{way:?}: added: {:?}", said.last()));
        assert_eq!((&kept.nodes, &kept.log_indexes), (&vec![near.url.clone()], &both), "{way:?}: kept as typed");
        assert_eq!(asked(&shell), vec![OWN_INDEX.to_string()], "{way:?}: the preset one is not asked; victim: one on a local fork whose new records read as not on chain");
        let listed = match app::cli_local::reply(&shell, Some("chain-list"), &[], &Applied::ChainsListed(1)) {
            Some(zikaron_glue::door::Reply::Done { answer }) => answer,
            other => panic!("{other:?}"),
        };
        let idle = format!("\"logIndexesIdle\":[\"{}\"]", zikaron_net::sayable(&given));
        assert!(listed.contains(&idle), "{way:?}: chain-list names it not used: {listed}");
        assert_eq!(kept.log_indexes_seeded, vec![given.clone()], "{way:?}: kept as the preset one, whatever the nodes were then");
        let _ = std::fs::remove_dir_all(&dir);
    }
    let (mut shell, dir) = shell_with_home("index-near-settings");
    let mut bare = app::own::row_watch(row);
    bare.nodes = vec![near.url.clone()];
    shell.commit_settings(|s| s.put_chain(bare.clone())).expect("the chain on this machine's node");
    let url = |u: &str| (row.chain_id.to_string(), u.to_string());
    for u in &both {
        let (chain, url) = url(u);
        assert!(matches!(apply(&mut shell, Action::AddLogIndex { chain, url }), Applied::LogIndexAdded { added: true, .. }));
    }
    assert_eq!((asked(&shell), shell.settings.chain(row.chain_id).map(|c| c.log_indexes_seeded.clone())), (vec![OWN_INDEX.to_string()], Some(vec![given.clone()])), "added on the settings page: the same");
    let (chain, gone) = url(&given);
    assert!(matches!(apply(&mut shell, Action::RemoveLogIndex { chain, url: gone }), Applied::LogIndexRemoved { left: 1 }));
    assert_eq!(public_again(&mut shell, row.chain_id), vec![OWN_INDEX.to_string()], "removed there, it is not put back with a public node");
    let _ = std::fs::remove_dir_all(&dir);
    let (mut shell, dir) = shell_with_home("index-near-old");
    shell.commit_settings(|s| s.chains.push(Chain { log_indexes: both.clone(), ..bare })).expect("written by the version before");
    assert_eq!(asked(&shell), vec![OWN_INDEX.to_string()], "one kept with no mark by an earlier version is judged by what it is; victim: one who added the chain with that version and still reads their fork by the real chain's logs");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_log_index_cleared_by_hand_stays_away_when_public_nodes_return_and_one_withdrawn_with_the_nodes_comes_back() {
    if super::alone_in(module_path!(), "a_log_index_cleared_by_hand_stays_away_when_public_nodes_return_and_one_withdrawn_with_the_nodes_comes_back") {
        return;
    }
    let (row, cells) = index_cells(OWN_PUBLIC, None);
    let given = row.log_indexes[0].to_string();
    let near = near_node(row);
    let forms: [(&str, Vec<(String, String)>, Vec<String>, Vec<String>); 3] = [
        ("cleared", vec![(given.clone(), String::new())], Vec::new(), Vec::new()),
        ("their own put in its place", vec![(given.clone(), OWN_INDEX.into())], vec![OWN_INDEX.into()], vec![OWN_INDEX.into()]),
        ("untouched", Vec::new(), Vec::new(), vec![given.clone()]),
    ];
    for way in [WayIn::Card, WayIn::FirstRun] {
        for (i, (form, typed, want, later)) in forms.iter().enumerate() {
            let (shell, dir) = index_home(&format!("index-cleared-{way:?}-{i}"), way);
            let (mut shell, said) = index_walked(shell, way, Some(&cells), typed, &near);
            let kept = shell.settings.chain(row.chain_id).cloned().unwrap_or_else(|| panic!("{way:?}, {form}: added: {:?}", said.last()));
            assert_eq!((&kept.nodes, &kept.log_indexes), (&vec![near.url.clone()], want), "{way:?}, {form}: kept as shown");
            assert_eq!(&public_again(&mut shell, row.chain_id), later, "{way:?}, {form}, then a public node; victim: one who cleared the index and finds it asked again, and one who never touched it and is left without");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

#[test]
fn a_log_index_cleared_in_the_first_run_is_not_filled_in_again_when_the_page_is_opened_once_more() {
    if super::alone_in(module_path!(), "a_log_index_cleared_in_the_first_run_is_not_filled_in_again_when_the_page_is_opened_once_more") {
        return;
    }
    use app::lang::{t, Key};
    use app::window::Walk;
    let (row, cells) = index_cells(OWN_PUBLIC, None);
    let given = row.log_indexes[0].to_string();
    let near = near_node(row);
    for (form, typed, back) in [("cleared", vec![(given.clone(), String::new())], false), ("untouched", Vec::new(), true)] {
        let (shell, dir) = index_home(&format!("index-again-{form}"), WayIn::FirstRun);
        let (shell, said) = index_walked(shell, WayIn::FirstRun, Some(&cells), &typed, &near);
        assert!(shell.settings.chain(row.chain_id).is_some_and(|c| c.log_indexes.is_empty()), "{form}: added with none: {said:?}");
        let ctx = zikaron_ui::egui::Context::default();
        zikaron_ui::skin::dress(&ctx);
        let press = |k: Key| Walk::Press(t(k).to_string());
        let steps = [press(Key::U3Custom), press(Key::WizardNext), Walk::Retype(near.url.clone(), OWN_PUBLIC.into())];
        let (_, said) = app::window::probe_walk(&ctx, shell, app::nav::Place::Home, Some(app::nav::Step::Network), &steps, 1100.0, 900.0);
        assert!(said[2].contains(&OWN_PUBLIC.to_string()), "{form}: the page with the chain kept, its node typed anew: {said:?}");
        assert_eq!(said[2].contains(&given), back, "{form}; victim: one who cleared it and finds it filled in when they step back");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

fn spelled_otherwise(given: &str) -> [(&'static str, String); 3] {
    let (host, path) = given.strip_prefix("https://").and_then(|r| r.split_once('/')).expect("a host and a path");
    [("a slash at its end", format!("{given}/")), ("its host in capitals", format!("https://{}/{path}", host.to_ascii_uppercase())), ("its port written", format!("https://{host}:443/{path}"))]
}

#[test]
fn a_preset_log_index_typed_another_way_is_the_preset_one_by_every_way_in() {
    if super::alone_in(module_path!(), "a_preset_log_index_typed_another_way_is_the_preset_one_by_every_way_in") {
        return;
    }
    let (row, cells) = index_cells(OWN_PUBLIC, None);
    let given = row.log_indexes[0].to_string();
    let near = near_node(row);
    let asked = |shell: &app::shell::Shell| app::chainx::log_indexes_of(&shell.settings);
    let chain = row.chain_id.to_string();
    let listed = |shell: &app::shell::Shell| match app::cli_local::reply(shell, Some("chain-list"), &[], &Applied::ChainsListed(1)) {
        Some(zikaron_glue::door::Reply::Done { answer }) => answer,
        other => panic!("{other:?}"),
    };
    let idle = format!("\"logIndexesIdle\":[\"{}\"]", zikaron_net::sayable(&given));
    for (i, (form, typed)) in spelled_otherwise(&given).into_iter().enumerate() {
        let (mut shell, dir) = shell_with_home(&format!("index-spelled-{i}"));
        let bare = Chain { nodes: vec![near.url.clone()], ..app::own::row_watch(row) };
        shell.commit_settings(|s| s.put_chain(bare.clone())).expect("the chain on this machine's node");
        assert!(matches!(apply(&mut shell, Action::AddLogIndex { chain: chain.clone(), url: typed.clone() }), Applied::LogIndexAdded { added: true, .. }));
        assert_eq!(asked(&shell), Vec::new(), "{form}, added in the settings or by log-index-add: not asked beside a node on this machine; victim: one on a local fork who typed the preset one by hand and whose logs come from the real chain");
        assert!(listed(&shell).contains(&idle), "{form}: chain-list names it not used: {}", listed(&shell));
        assert_eq!(shell.settings.chain(row.chain_id).map(|c| c.log_indexes.clone()), Some(vec![given.clone()]), "{form}: kept as the preset is written");
        assert!(matches!(apply(&mut shell, Action::AddLogIndex { chain: chain.clone(), url: given.clone() }), Applied::LogIndexAdded { added: false, .. }), "{form}: listed once");
        assert!(matches!(apply(&mut shell, Action::RemoveLogIndex { chain: chain.clone(), url: typed.clone() }), Applied::LogIndexRemoved { left: 0 }), "{form}: removed by the way it was typed");
        assert_eq!(public_again(&mut shell, row.chain_id), Vec::<String>::new(), "{form}: removed, it is not put back with a public node");
        let _ = std::fs::remove_dir_all(&dir);

        let (mut shell, dir) = shell_with_home(&format!("index-spelled-old-{i}"));
        shell.commit_settings(|s| s.chains.push(Chain { log_indexes: vec![typed.clone()], ..bare })).expect("written by the version before");
        assert_eq!(asked(&shell), Vec::new(), "{form}, kept so by the version before: judged alike");
        assert_eq!(public_again(&mut shell, row.chain_id), vec![typed.clone()], "{form}: with a public node it is that one, not a second beside it");
        let _ = std::fs::remove_dir_all(&dir);

        for way in [WayIn::FirstRun, WayIn::Card] {
            let (shell, dir) = index_home(&format!("index-spelled-{way:?}-{i}"), way);
            let (shell, said) = index_walked(shell, way, Some(&cells), &[(given.clone(), typed.clone())], &near);
            let kept = shell.settings.chain(row.chain_id).cloned().unwrap_or_else(|| panic!("{way:?}, {form}: added: {:?}", said.last()));
            assert_eq!((kept.log_indexes, kept.log_indexes_seeded, asked(&shell)), (vec![given.clone()], vec![given.clone()], Vec::new()), "{way:?}, {form}: the preset one");
            let _ = std::fs::remove_dir_all(&dir);
            let (shell, dir) = index_home(&format!("index-spelled-gone-{way:?}-{i}"), way);
            let (mut shell, said) = index_walked(shell, way, Some(&cells), &[(given.clone(), typed.clone()), (typed.clone(), String::new())], &near);
            assert!(shell.settings.chain(row.chain_id).is_some_and(|c| c.log_indexes.is_empty()), "{way:?}, {form}: added with none: {:?}", said.last());
            assert_eq!(public_again(&mut shell, row.chain_id), Vec::<String>::new(), "{way:?}, {form}, then cleared: not put back");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
    let (mut shell, dir) = shell_with_home("index-spelled-other");
    shell.commit_settings(|s| s.put_chain(Chain { nodes: vec![near.url.clone()], ..app::own::row_watch(row) })).expect("the chain on this machine's node");
    let other = format!("{given}/more");
    assert!(matches!(apply(&mut shell, Action::AddLogIndex { chain, url: other.clone() }), Applied::LogIndexAdded { added: true, .. }));
    assert_eq!(asked(&shell), vec![(row.chain_id, other)], "another path of that host is the owner's own");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_log_index_withdrawn_with_the_nodes_is_not_taken_as_cleared_and_one_cleared_stays_so_through_a_slip() {
    if super::alone_in(module_path!(), "a_log_index_withdrawn_with_the_nodes_is_not_taken_as_cleared_and_one_cleared_stays_so_through_a_slip") {
        return;
    }
    let (row, cells) = index_cells(OWN_PUBLIC, None);
    let given = row.log_indexes[0].to_string();
    let near = near_node(row);
    let empty = "https://\u{2026}".to_string();
    let edit = |from: &str, to: &str| (from.to_string(), to.to_string());
    for way in [WayIn::FirstRun, WayIn::Card] {
        let (shell, dir) = index_home(&format!("index-near-first-{way:?}"), way);
        let (mut shell, said) = index_walked(shell, way, Some(&cells), &[edit(OWN_PUBLIC, &near.url), edit(&empty, OWN_INDEX)], &near);
        assert_eq!(shell.settings.chain(row.chain_id).map(|c| c.log_indexes.clone()), Some(vec![OWN_INDEX.to_string()]), "{way:?}: {:?}", said.last());
        assert_eq!(public_again(&mut shell, row.chain_id), vec![OWN_INDEX.to_string(), given.clone()], "{way:?}: the nodes took the preset one away, not the person: back with a public node; victim: one who only filled in their own and is left without the preset one");
        let _ = std::fs::remove_dir_all(&dir);

        let (shell, dir) = index_home(&format!("index-slip-{way:?}"), way);
        let (mut shell, said) = index_walked(shell, way, Some(&cells), &[edit(&given, ""), edit(OWN_PUBLIC, &near.url), edit(&empty, "x"), edit("x", "")], &near);
        assert!(said.iter().any(|s| s.iter().any(|w| w == "x")), "{way:?}: the slip was typed");
        assert!(shell.settings.chain(row.chain_id).is_some_and(|c| c.log_indexes.is_empty()), "{way:?}: added with none: {:?}", said.last());
        assert_eq!(public_again(&mut shell, row.chain_id), Vec::<String>::new(), "{way:?}: cleared, then a letter typed and taken out: still cleared; victim: one who cleared it and finds it asked again");
        let _ = std::fs::remove_dir_all(&dir);
    }
    let (shell, dir) = shell_with_home("index-back-to-public");
    let (_, said) = index_walked(shell, WayIn::Card, Some(&cells), &[edit(OWN_PUBLIC, "http://127.0.0.1:9"), edit(&empty, OWN_INDEX), edit("http://127.0.0.1:9", "https://two.example")], &near);
    let shown = &said[5];
    assert!(shown.iter().any(|w| w == "https://two.example") && shown.iter().any(|w| w == OWN_INDEX) && !shown.iter().any(|w| w.contains(&given)), "the card shows their own alone: {shown:?}");
    let _ = std::fs::remove_dir_all(&dir);
    let (mut shell, dir) = shell_with_home("index-back-to-public-landed");
    let (_, cells) = index_cells(OWN_PUBLIC, Some(OWN_INDEX));
    let (kept, _) = index_landed(&mut shell, &cells);
    assert_eq!((kept.log_indexes, kept.log_indexes_seeded, public_again(&mut shell, row.chain_id)), (vec![OWN_INDEX.to_string()], vec![given], vec![OWN_INDEX.to_string()]), "what the card shows is what is kept, none added behind it");
    let _ = std::fs::remove_dir_all(&dir);
}
