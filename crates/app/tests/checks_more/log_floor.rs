use super::send_gates::{first_param, node, Node, Reply};
use app::action::{apply, Action, Applied};

const REGISTRY_CODE: &str = include_str!("../../../zikaron-send/tests/data/ZikaronRegistry.runtime.hex");
const REVOCATION_CODE: &str = include_str!("../../../zikaron-send/tests/data/ZikaronRevocation.runtime.hex");
const BOOK_CODE: &str = include_str!("../../../zikaron-send/tests/data/SuccessionBook.runtime.hex");
const CHAIN: u64 = 11_155_111;

fn row() -> zikaron_anchor::deploy::Row {
    *zikaron_anchor::deploy::ROWS.iter().find(|r| r.chain_id == CHAIN).expect("the preset row")
}

fn sepolia(head: u64) -> Node {
    let reg = row().registry.to_ascii_lowercase();
    let rev = zikaron::hexfmt::encode(&zikaron_anchor::revoke::at(CHAIN).expect("revocations"));
    let book = zikaron::hexfmt::encode(&zikaron_anchor::book::at(CHAIN).expect("book"));
    node(move |method, body| {
        Reply::Result(match method {
            "eth_chainId" => format!("\"0x{CHAIN:x}\""),
            "eth_blockNumber" => format!("\"0x{head:x}\""),
            "eth_getBlockByNumber" => format!("{{\"hash\":\"0x{:064x}\",\"number\":\"0x{head:x}\",\"timestamp\":\"0x6d0f3a00\",\"baseFeePerGas\":\"0x1\"}}", head),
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
                format!("\"{code}\"")
            }
            "eth_getLogs" => "[]".into(),
            _ => "null".into(),
        })
    })
}

fn starts(n: &Node) -> Vec<u64> {
    n.asked("eth_getLogs")
        .iter()
        .flat_map(|b| b.split("\"fromBlock\":\"0x").skip(1).filter_map(|r| r.split('"').next().and_then(|h| u64::from_str_radix(h, 16).ok())).collect::<Vec<_>>())
        .collect()
}

fn payload() -> String {
    let secret = app::key::Secret::take([0x5a; 32]).expect("a key");
    let genesis = app::entryx::genesis(&secret, "log floor").expect("genesis");
    let d = app::grantx::Draft { grantee: format!("0x{}", "33".repeat(20)), work: format!("0x{}", "44".repeat(32)), terms: format!("0x{}", "55".repeat(32)), ..Default::default() };
    let g = app::entryx::seal(&secret, "grant", 1, Some(&genesis.id), app::grantx::grant_body(&d).expect("a body")).expect("a grant");
    zikaron_kit::v2::doc::badge_encode(&[g.bytes]).expect("a code")
}

fn checked(shell: &mut app::shell::Shell, typed: &str, url: &str, from: &str) -> String {
    let a = Action::CheckPayload { typed: typed.into(), ledgers: String::new(), endpoints: format!("{CHAIN}={url}"), registry: row().registry.into(), from_block: from.into(), now: "150".into(), file: String::new(), terms: String::new() };
    assert!(matches!(apply(shell, a), Applied::Started(app::task::Kind::Check)), "the check starts");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while shell.tasks.in_flight(app::task::Kind::Check) && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    shell.drain();
    let faults: Vec<String> = shell.faults.iter().map(|f| format!("{} {}", f.said(), f.tail())).collect();
    let c = shell.checked.as_ref().unwrap_or_else(|| panic!("checked: {faults:?} {:?}", shell.failed));
    format!("{:?} {:?} {:?} {:?}", c.judged, c.refused, c.found, c.missed)
}

#[test]
fn checking_against_a_preset_registry_asks_no_logs_before_its_deployment_block() {
    if super::alone_in(module_path!(), "checking_against_a_preset_registry_asks_no_logs_before_its_deployment_block") {
        return;
    }
    super::vault_open();
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let typed = payload();
    let deployed = row().from_block;
    let head = deployed + 300;
    let mut said = Vec::new();
    for from in ["", "0", &deployed.to_string()] {
        let n = sepolia(head);
        said.push(checked(&mut shell, &typed, &n.url, from));
        let asked = starts(&n);
        assert!(!asked.is_empty(), "start {from:?}: the registry's logs were asked");
        assert!(asked.iter().all(|s| *s >= deployed), "start {from:?}: no log question before block {deployed}: {asked:?}");
    }
    assert!(said.iter().all(|s| *s == said[2]), "the same answer as read from the deployment block: {said:?}");
}
