use super::a8_send::{first_param, node, Node, Reply};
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
    Action::AddChain { name: "私链".into(), chain: chain.into(), from_block: "3".into(), nodes: nodes.into(), rest: String::new(), registry: registry.into(), revocations: hex(&REV), book: hex(&BOOK) }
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
fn a_home_made_in_test_mode_adds_and_moves_to_no_chain_and_the_test_chain_is_otherwise_a_chain_like_any() {
    let (mut shell, dir) = shell_with_home("test-mode");
    let test = app::deploy::test_row().expect("test mode's row");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: test.name.into() }), Applied::NetworkChosen { .. }), "the switch turned on");
    assert!(shell.settings.test_mode() && shell.settings.chain_id() == Some(test.chain_id), "a home made in test mode carries the mark");
    assert!(app::settings::Settings::read(shell.home.as_ref().expect("home")).expect("read").test_mode(), "the mark is kept on disk");
    let good = contracts(BOOK_CODE);
    assert_eq!(refused(apply(&mut shell, add("31337", &good.url, &hex(&REG)))), "TEST_MODE_FIXED");
    shell.commit_settings(|s| s.put_chain(Chain::new(31337, Standing::Watch, REG, 0))).expect("a chain laid");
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
    assert_eq!(refused(apply(&mut shell, Action::RemoveLogIndex { chain: "10".into(), url: url.into() })), "SETTINGS_SHAPE", "not listed on that chain");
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
    let choose = |nodes: &str, book_cell: &str| Action::ChooseChain { name: "私链".into(), chain: "31337".into(), from_block: "3".into(), nodes: nodes.into(), rest: "https://api.etherscan.io/v2/api".into(), registry: hex(&REG), revocations: hex(&REV), book: book_cell.into() };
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
    let (mut shell, dir) = shell_with_home("watch-test");
    let test = app::deploy::test_row().expect("the test row");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }));
    shell.commit_settings(|s| s.put_chain(Chain::new(10, Standing::Watch, [0x22; 20], 0))).expect("a watched chain");
    let machine_before = app::machine::read().ok().and_then(|m| m.network);
    assert_eq!(refused(apply(&mut shell, Action::ChooseNetwork { name: test.name.into() })), "TEST_MODE_WATCHING", "victim: one whose test home would read a chain its page does not show");
    assert!(!shell.settings.test_mode() && shell.settings.chain(10).is_some(), "nothing moves");
    assert_eq!(app::machine::read().ok().and_then(|m| m.network), machine_before, "the machine's choice neither");
    assert!(matches!(apply(&mut shell, Action::RemoveChain { chain: "10".into() }), Applied::ChainRemoved { .. }));
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: test.name.into() }), Applied::NetworkChosen { .. }));
    assert!(shell.settings.test_mode() && shell.settings.watched().iter().map(|n| n.chain_id).collect::<Vec<_>>() == vec![11_155_420], "removed first, then test mode, watching OP Sepolia alone");
    let _ = std::fs::remove_dir_all(&dir);
}

const OP_SEPOLIA: u64 = 11_155_420;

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

#[test]
fn test_mode_writes_to_sepolia_and_watches_op_sepolia_whichever_row_is_named() {
    let (mut shell, dir) = shell_with_home("test-set");
    let op = app::deploy::named("op-sepolia").expect("OP Sepolia is a row");
    for name in ["op-sepolia", "sepolia"] {
        assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: name.into() }), Applied::NetworkChosen { .. }), "{name}");
        assert!(shell.settings.test_mode(), "{name}: test mode");
        assert_eq!(set_of(&shell.settings), vec![(11_155_111, Standing::Write), (OP_SEPOLIA, Standing::Watch)], "{name}: guards the set laid whole on a new test home; victim: one trying an L2 in test mode");
        let c = shell.settings.chain(OP_SEPOLIA).cloned().expect("OP Sepolia laid");
        assert_eq!((c.registry, c.from_block, c.revocations, c.book), (op.registry_address().0, 52_436_763, zikaron_anchor::revoke::at(OP_SEPOLIA), zikaron_anchor::book::at(OP_SEPOLIA)), "{name}: the table's three contracts");
        assert_eq!(c.nodes, op.nodes.iter().map(|u| u.to_string()).collect::<Vec<_>>(), "{name}: the row's nodes");
        assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: app::deploy::DEFAULT.into() }), Applied::NetworkChosen { .. }));
        assert!(!shell.settings.test_mode(), "{name}: off again");
        assert_eq!(set_of(&shell.settings), vec![(1, Standing::Write)], "{name}: the main home carries no test chain");
    }
    let on_disk = app::settings::Settings::read(shell.home.as_ref().expect("home")).expect("reads");
    assert_eq!(set_of(&on_disk), vec![(1, Standing::Write)], "and on disk");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_test_home_adds_moves_and_removes_no_chain_of_its_set() {
    let (mut shell, dir) = shell_with_home("test-set-fixed");
    assert!(matches!(apply(&mut shell, Action::ChooseNetwork { name: "sepolia".into() }), Applied::NetworkChosen { .. }));
    let good = contracts(BOOK_CODE);
    assert_eq!(refused(apply(&mut shell, add("31337", &good.url, &hex(&REG)))), "TEST_MODE_FIXED", "add");
    assert_eq!(refused(apply(&mut shell, Action::MoveChain { chain: OP_SEPOLIA.to_string() })), "TEST_MODE_FIXED", "move");
    assert_eq!(refused(apply(&mut shell, Action::RemoveChain { chain: OP_SEPOLIA.to_string() })), "TEST_MODE_FIXED", "remove; victim: one whose test home would lose its L2");
    assert_eq!(refused(apply(&mut shell, Action::RemoveChain { chain: "11155111".into() })), "CHAIN_KEPT", "the writing chain as before");
    assert_eq!(set_of(&shell.settings), vec![(11_155_111, Standing::Write), (OP_SEPOLIA, Standing::Watch)], "exactly the two");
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
    let cells = Action::AddChain { name: String::new(), chain: OP_SEPOLIA.to_string(), from_block: "52436763".into(), nodes: node.url.clone(), rest: String::new(), registry: at(app::own::Contract::Registry), revocations: at(app::own::Contract::Revocations), book: at(app::own::Contract::Book) };
    assert_eq!(apply(&mut shell, cells), Applied::Started(Kind::ChainCheck));
    assert!(checked(&mut shell).iter().all(|(_, x)| x.passed()), "the three pass");
    assert_eq!(set_of(&shell.settings), vec![(1, Standing::Write), (OP_SEPOLIA, Standing::Watch)], "added by its cells as any chain, no test mode");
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
    let own = dir.join("own");
    for (at, nodes) in [(&dir, vec![row.nodes[0].to_string()]), (&own, vec!["http://127.0.0.1:9".to_string()])] {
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
    assert_eq!(read(&shell), vec![row.log_indexes[0].to_string()], "read while the chain reads a preset node");
    let put = |shell: &mut app::shell::Shell, nodes: Vec<String>| shell.commit_settings(|s| if let Some(c) = s.chain_mut(row.chain_id) { c.nodes = nodes }).expect("saved");
    put(&mut shell, vec!["http://127.0.0.1:9".into()]);
    assert!(read(&shell).is_empty(), "the public nodes all the owner's: the seeded log index node is not read; victim: one on a fork whose own anchors would read as not on chain");
    assert_eq!(indexes(&shell), vec![row.log_indexes[0].to_string()], "and still listed");
    let hand = "http://127.0.0.1:11/logs";
    assert!(matches!(apply(&mut shell, Action::AddLogIndex { chain: row.chain_id.to_string(), url: hand.into() }), Applied::LogIndexAdded { added: true, .. }));
    assert_eq!(read(&shell), vec![hand.to_string()], "one added by hand is read");
    assert!(matches!(apply(&mut shell, Action::RemoveLogIndex { chain: row.chain_id.to_string(), url: hand.into() }), Applied::LogIndexRemoved { left: 1 }));
    put(&mut shell, vec![row.nodes[0].to_string()]);
    assert_eq!(read(&shell), vec![row.log_indexes[0].to_string()], "a preset node put back: read again");
    assert!(matches!(apply(&mut shell, Action::RemoveLogIndex { chain: row.chain_id.to_string(), url: row.log_indexes[0].into() }), Applied::LogIndexRemoved { left: 0 }));
    drop(shell);
    let shell = opened_test_home(&dir);
    assert!(indexes(&shell).is_empty(), "one the owner removed is not put back at the next opening; victim: one whose removal is undone each time");
    drop(shell);
    let shell = opened_test_home(&own);
    assert!(indexes(&shell).is_empty(), "a home reading through its own nodes alone takes none; victim: one on a local fork whose logs would come from the real chain");
    drop(shell);
    let _ = std::fs::remove_dir_all(&dir);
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
    app::own::set_row_nodes(OP_SEPOLIA, Some(vec![dead]));
    let mut shell = opened_test_home(&dir);
    assert!(filled(&mut shell), "opening a test home missing OP Sepolia reads it in the background");
    assert_eq!(set_of(&shell.settings), vec![(11_155_111, Standing::Write)], "no node answers: nothing saved this time");
    assert!(shell.faults.is_empty(), "and nothing said: {:?}", shell.faults.iter().map(|f| f.said()).collect::<Vec<_>>());
    drop(shell);
    let node = table_contracts("0xaa37dc", OP_SEPOLIA);
    app::own::set_row_nodes(OP_SEPOLIA, Some(vec![node.url.clone()]));
    let mut shell = opened_test_home(&dir);
    assert!(filled(&mut shell), "read again on the next opening");
    assert_eq!(set_of(&shell.settings), vec![(11_155_111, Standing::Write), (OP_SEPOLIA, Standing::Watch)], "the three pass: OP Sepolia watched");
    assert_eq!(shell.settings.chain(OP_SEPOLIA).map(|c| c.nodes.clone()), Some(vec![node.url.clone()]));
    drop(shell);
    let mut shell = opened_test_home(&dir);
    assert!(!filled(&mut shell), "filled once: no read again");
    assert_eq!(set_of(&shell.settings), vec![(11_155_111, Standing::Write), (OP_SEPOLIA, Standing::Watch)], "and no second row");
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
    let _ = std::fs::remove_dir_all(&dir);
}
