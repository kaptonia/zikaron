use super::send_gates::{first_param, hash_of, node, Node, Reply};
use super::vault_open;
use app::action::{apply, Action, Applied};
use app::fault::{Fault, Known};
use app::task::{Done, Kind};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use zikaron_ethbridge::abi;
use zikaron_ethbridge::judge::State;
use zikaron_ethbridge::table as eb;

const SEPOLIA: u64 = 11_155_111;
const OP_SEPOLIA: u64 = 11_155_420;
const PORTAL: &str = "0x16fc5058f25648194471939df75cf27a2fdc48bc";
const BLOCK_HASH: &str = "0xb1390256224338dfea6760fc34f078b260be437078edcc67a5b75cb3d182a0f3";
const DEPOSITED_DATA: &str = "0x0000000000000000000000000000000000000000000000000000000000000020000000000000000000000000000000000000000000000000000000000000020d0000000000000000000000000000000000000000000000007ce66c50e28400000000000000000000000000000000000000000000000000007ce66c50e2840000000000000007e17600d764ad0b000100000000000000000000000000000000000000000000000000000009f3330000000000000000000000003154cf16ccdb4c6d922629664174b904d80f2c3500000000000000000000000042000000000000000000000000000000000000100000000000000000000000000000000000000000000000007ce66c50e28400000000000000000000000000000000000000000000000000000000000000030d4000000000000000000000000000000000000000000000000000000000000000c000000000000000000000000000000000000000000000000000000000000000c41635f5fd000000000000000000000000a91c2397677b726e727befdd6bf047d03ee35db8000000000000000000000000a91c2397677b726e727befdd6bf047d03ee35db80000000000000000000000000000000000000000000000007ce66c50e28400000000000000000000000000000000000000000000000000000000000000000080000000000000000000000000000000000000000000000000000000000000000e73757065726272696467653130340000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
const ARRIVAL: &str = "0xed4fb22ea826f64e0348f1c2d2d1998c42fa0e905c89dd2b8afb75f911205ba4";
const ONE_ETH: &str = "\"0xde0b6b3a7640000\"";
const TENTH: u128 = 100_000_000_000_000_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum L2 {
    Pending,
    Done,
    Unfinished,
    Failed,
}

pub(super) struct World {
    code: bool,
    balance: String,
    sent: Vec<String>,
    noted: Vec<bool>,
    logs: bool,
    l2: L2,
    reverted: bool,
    down: bool,
    l2_down: bool,
    l2_odd: bool,
    sour: Vec<String>,
    hold: bool,
    me: String,
    home: PathBuf,
}

pub(super) type Shared = Arc<Mutex<World>>;

pub(super) fn arrives(w: &Shared, done: bool) {
    w.lock().expect("world").l2 = if done { L2::Done } else { L2::Pending };
}

pub(super) fn reverts(w: &Shared) {
    w.lock().expect("world").reverted = true;
}

fn topic(me: &str) -> String {
    zikaron_ethbridge::find::key_topic(me)
}

fn word(n: u128) -> String {
    format!("{n:064x}")
}

fn initiated(w: &World, tx: &str) -> String {
    format!(
        "{{\"address\":\"{}\",\"topics\":[\"{}\",\"{}\",\"{}\"],\"data\":\"0x{}{}{}\",\"blockNumber\":\"0x1ff0\",\"transactionHash\":\"{tx}\",\"transactionIndex\":\"0x0\",\"blockHash\":\"{BLOCK_HASH}\",\"logIndex\":\"0x1\",\"removed\":false}}",
        eb::TO_OP_SEPOLIA.bridge.send.to_ascii_lowercase(),
        abi::hex_of(&abi::ETH_DEPOSIT_INITIATED.topic0()),
        topic(&w.me),
        topic(&w.me),
        word(TENTH),
        word(64),
        word(0)
    )
}

fn deposited(tx: &str) -> String {
    format!(
        "{{\"address\":\"{PORTAL}\",\"topics\":[\"{}\",\"0x000000000000000000000000977f82a600a1414e583f7f13623f1ac5d58b1c0b\",\"0x0000000000000000000000004200000000000000000000000000000000000007\",\"0x{}\"],\"data\":\"{DEPOSITED_DATA}\",\"blockNumber\":\"0x1ff0\",\"transactionHash\":\"{tx}\",\"transactionIndex\":\"0x0\",\"blockHash\":\"{BLOCK_HASH}\",\"logIndex\":\"0x12a\",\"removed\":false}}",
        abi::hex_of(&abi::TRANSACTION_DEPOSITED.topic0()),
        word(0)
    )
}

fn receipt(tx: &str, status: u8, logs: &str) -> String {
    format!("{{\"transactionHash\":\"{tx}\",\"status\":\"0x{status}\",\"blockNumber\":\"0x1ff0\",\"blockHash\":\"{BLOCK_HASH}\",\"gasUsed\":\"0x30d40\",\"effectiveGasPrice\":\"0x3b9aca00\",\"cumulativeGasUsed\":\"0x30d40\",\"logs\":[{logs}]}}")
}

fn recorded(w: &World, tx: &str) -> bool {
    app::bridge::flows(&app::home::Home::bare(w.home.clone())).is_ok_and(|rows| rows.iter().any(|f| f.steps.iter().any(|s| s.tx.eq_ignore_ascii_case(tx))))
}

fn sepolia(world: Shared) -> Node {
    node(move |method, body| {
        while method == "eth_getBalance" && world.lock().expect("world").hold {
            std::thread::sleep(Duration::from_millis(5));
        }
        let mut w = world.lock().expect("world");
        let p = first_param(body).to_ascii_lowercase();
        if w.down {
            return Reply::Close;
        }
        Reply::Result(match method {
            "eth_chainId" => "\"0xaa36a7\"".into(),
            "eth_blockNumber" => "\"0x2000\"".into(),
            "eth_getBlockByNumber" => "{\"baseFeePerGas\":\"0x3b9aca00\",\"number\":\"0x2000\",\"timestamp\":\"0x64\"}".into(),
            "eth_feeHistory" => "{\"oldestBlock\":\"0x1ffe\",\"gasUsedRatio\":[0.5,0.25,0.125],\"reward\":[[\"0x5f5e100\"],[\"0x5f5e100\"],[\"0x5f5e100\"]]}".into(),
            "eth_estimateGas" => "\"0x30d40\"".into(),
            "eth_getBalance" => w.balance.clone(),
            "eth_getTransactionCount" => format!("\"0x{:x}\"", w.sent.len()),
            "eth_getCode" if w.code && p == eb::TO_OP_SEPOLIA.bridge.send.to_ascii_lowercase() => "\"0x6080\"".into(),
            "eth_getCode" => "\"0x\"".into(),
            "eth_getLogs" if w.logs => format!("[{}]", w.sent.iter().map(|tx| initiated(&w, tx)).collect::<Vec<_>>().join(",")),
            "eth_getLogs" => "[]".into(),
            "eth_sendRawTransaction" => {
                let tx = hash_of(&first_param(body)).to_ascii_lowercase();
                let noted = recorded(&w, &tx);
                w.noted.push(noted);
                w.sent.push(tx.clone());
                format!("\"{tx}\"")
            }
            "eth_getTransactionReceipt" if w.sent.contains(&p) => receipt(&p, if w.reverted || w.sour.contains(&p) { 0 } else { 1 }, &format!("{},{}", initiated(&w, &p), deposited(&p))),
            "eth_getTransactionReceipt" if p.starts_with("0xabab") => receipt(&p, 1, ""),
            "eth_getTransactionByHash" if w.sent.contains(&p) || p.starts_with("0xabab") => {
                format!("{{\"hash\":\"{p}\",\"blockNumber\":\"0x1ff0\",\"from\":\"{}\",\"input\":\"0x\",\"value\":\"0x{:x}\"}}", w.me, TENTH)
            }
            _ => "null".into(),
        })
    })
}

fn op_sepolia(world: Shared) -> Node {
    node(move |method, body| {
        let w = world.lock().expect("world");
        if w.l2_down {
            return Reply::Close;
        }
        let p = first_param(body).to_ascii_lowercase();
        let finalized = format!(
            "{{\"address\":\"{}\",\"topics\":[\"{}\"],\"data\":\"0x\",\"blockNumber\":\"0x10\",\"transactionHash\":\"{ARRIVAL}\",\"transactionIndex\":\"0x0\",\"blockHash\":\"{BLOCK_HASH}\",\"logIndex\":\"0x0\",\"removed\":false}}",
            eb::L2_BRIDGE.to_ascii_lowercase(),
            abi::hex_of(&abi::finalized_topic(true))
        );
        Reply::Result(match method {
            "eth_chainId" => "\"0xaa37dc\"".into(),
            "eth_blockNumber" => "\"0x10\"".into(),
            "eth_getTransactionReceipt" if p == ARRIVAL && w.l2_odd => "{\"transactionHash\":\"0x01\"}".into(),
            "eth_getTransactionReceipt" if p == ARRIVAL => match w.l2 {
                L2::Pending => "null".into(),
                L2::Done => receipt(ARRIVAL, 1, &finalized),
                L2::Unfinished => receipt(ARRIVAL, 1, ""),
                L2::Failed => receipt(ARRIVAL, 0, ""),
            },
            _ => "null".into(),
        })
    })
}

pub(super) fn homes(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("zk-bridge-{name}-{}", std::process::id()))
}

pub(super) fn bench(name: &str, both: bool) -> (app::shell::Shell, Shared, Node, Node) {
    vault_open();
    zikaron_anchor::patience::set_waits(Some(Duration::ZERO));
    let dir = homes(name);
    let _ = std::fs::remove_dir_all(&dir);
    let home = dir.join("home");
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let me = super::seated(&mut shell, &home);
    answers!(apply(&mut shell, Action::OpenHome { root: home.display().to_string() }), Applied::Homed { .. });
    let world: Shared = Arc::new(Mutex::new(World { code: true, balance: ONE_ETH.into(), sent: Vec::new(), noted: Vec::new(), logs: false, l2: L2::Pending, reverted: false, down: false, l2_down: false, l2_odd: false, sour: Vec::new(), hold: false, me: me.hex().to_ascii_lowercase(), home: home.clone() }));
    let (l1, l2) = (sepolia(world.clone()), op_sepolia(world.clone()));
    let test = app::deploy::test_row().expect("the test row");
    shell.settings.put_write(SEPOLIA, test.registry_address(), 0x1000, vec![l1.url.clone()]);
    if both {
        op_added(&mut shell, &l2);
    }
    shell.endpoints = vec![app::chainx::Endpoint::at(SEPOLIA, l1.url.clone())];
    (shell, world, l1, l2)
}

fn op_added(shell: &mut app::shell::Shell, l2: &Node) {
    let mut c = zikaron_seal::ground::Chain::new(OP_SEPOLIA, zikaron_seal::ground::Standing::Watch, [0x22; 20], 1);
    c.nodes = vec![l2.url.clone()];
    shell.settings.put_chain(c);
}

fn landed(shell: &mut app::shell::Shell, kind: Kind) -> Result<Done, Fault> {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(o) = shell.drain().into_iter().find(|o| o.kind == kind) {
            return o.result;
        }
        assert!(Instant::now() < until, "{kind:?} landed");
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub(super) fn bridge(shell: &mut app::shell::Shell, amount: &str, estimate: bool) -> Result<Done, Fault> {
    let kind = if estimate { Kind::BridgeTrial } else { Kind::BridgeSend };
    match apply(shell, Action::Bridge { from: None, to: None, amount: amount.into(), estimate }) {
        Applied::Started(k) if k == kind => landed(shell, kind),
        Applied::Trouble(f) => Err(f),
        other => panic!("{amount}: {other:?}"),
    }
}

pub(super) fn read(shell: &mut app::shell::Shell, scan: bool, find: Option<(u64, String)>) -> Result<Done, Fault> {
    match apply(shell, Action::ReadBridges { scan, find }) {
        Applied::Started(Kind::BridgeRead) => landed(shell, Kind::BridgeRead),
        Applied::Trouble(f) => Err(f),
        other => panic!("read: {other:?}"),
    }
}

fn refused(got: Result<Done, Fault>) -> Option<Known> {
    match got {
        Err(f) => f.which(),
        Ok(d) => panic!("refused, not {d:?}"),
    }
}

pub(super) fn rows(got: Result<Done, Fault>) -> (Vec<(State, String)>, Vec<u64>, Option<String>, Vec<app::bridge::Scanned>) {
    match got {
        Ok(Done::Bridges { shown, found, scanned }) => {
            let rows = shown.rows.expect("the record reads");
            (rows.iter().map(|r| (r.state, r.tx())).collect(), shown.arrived, found, scanned)
        }
        other => panic!("a reading, not {other:?}"),
    }
}

#[test]
fn a_deposit_is_refused_by_name_at_each_gate_then_priced_sent_with_its_record_kept_first_and_judged_to_arrival() {
    if super::alone_in(module_path!(), "a_deposit_is_refused_by_name_at_each_gate_then_priced_sent_with_its_record_kept_first_and_judged_to_arrival") {
        return;
    }
    let (mut shell, world, l1, l2) = bench("send", false);
    assert_eq!(refused(bridge(&mut shell, "0.1", true)), Some(Known::BridgeNotHome), "guards a home without OP Sepolia; victim: one depositing to a chain the home does not read");
    op_added(&mut shell, &l2);
    assert_eq!(refused(bridge(&mut shell, "abc", true)), Some(Known::BridgeAmount), "guards an amount that is no number");
    assert_eq!(refused(bridge(&mut shell, "0.0000000000000000001", true)), Some(Known::BridgeAmount), "guards an amount finer than a wei");
    assert_eq!(refused(bridge(&mut shell, "0", true)), Some(Known::BridgeZero), "guards a zero deposit");
    world.lock().expect("world").code = false;
    assert_eq!(refused(bridge(&mut shell, "0.1", true)), Some(Known::BridgeNoBridge), "guards a bridge with no code on the chain");
    world.lock().expect("world").code = true;
    world.lock().expect("world").balance = "\"0x16345785d8a0000\"".into();
    assert_eq!(refused(bridge(&mut shell, "0.1", true)), Some(Known::BridgeShort), "guards an amount the fee would leave short");
    world.lock().expect("world").balance = ONE_ETH.into();
    assert!(l1.raws().is_empty(), "nothing broadcast while refused");
    let trial = match bridge(&mut shell, "0.1", true) {
        Ok(Done::BridgeTried(t)) => t,
        other => panic!("priced: {other:?}"),
    };
    assert_eq!((trial.from, trial.to, trial.amount, trial.held), (SEPOLIA, OP_SEPOLIA, TENTH, 1_000_000_000_000_000_000), "guards the trial's route and amount");
    assert!(trial.fee_cap > 0 && trial.expect_secs == 1_800, "{trial:?}");
    assert!(l1.raws().is_empty(), "a trial broadcasts nothing");
    let all = match bridge(&mut shell, "all", true) {
        Ok(Done::BridgeTried(t)) => t,
        other => panic!("all priced: {other:?}"),
    };
    assert!(all.amount < 1_000_000_000_000_000_000 && all.amount + all.fee_cap <= 1_000_000_000_000_000_000, "guards all leaving the fee: {all:?}");
    let sent = match bridge(&mut shell, "0.1", false) {
        Ok(Done::Bridged(s)) => s,
        other => panic!("sent: {other:?}"),
    };
    {
        let w = world.lock().expect("world");
        assert_eq!(w.sent, vec![sent.tx.clone()], "one broadcast, its hash answered");
        assert_eq!(w.noted, vec![true], "guards the record holding the hash before the broadcast; victim: one whose deposit in flight vanishes from the list");
    }
    assert_eq!(refused(bridge(&mut shell, "0.1", true)), Some(Known::BridgeInFlight), "guards a second deposit while one is in flight");
    let (r, arrived, _, _) = rows(read(&mut shell, false, None));
    assert_eq!(r, vec![(State::Arriving, sent.tx.clone())], "on chain, waiting on OP Sepolia");
    assert!(arrived.is_empty());
    let home = app::home::Home::bare(homes("send").join("home"));
    let ask = app::bridge::Ask::of(&shell.settings, &shell.endpoints, None, None).expect("an ask");
    let began = app::bridge::flows(&home).expect("reads")[0].began;
    let late = app::bridge::judge_all(&home, &ask.eps, None, began + 1_801, true).expect("judged");
    assert_eq!(late.rows.iter().map(|r| r.state).collect::<Vec<_>>(), vec![State::Late], "guards a deposit past its expected time said late");
    world.lock().expect("world").l2 = L2::Unfinished;
    let (r, _, _, _) = rows(read(&mut shell, false, None));
    assert_eq!(r, vec![(State::Unfinished, sent.tx.clone())], "reached but not credited");
    world.lock().expect("world").l2 = L2::Done;
    let (r, arrived, _, _) = rows(read(&mut shell, false, None));
    assert!(r.is_empty(), "an arrived deposit leaves the list: {r:?}");
    assert_eq!(arrived, vec![OP_SEPOLIA], "guards the arrival told once");
    assert!(app::bridge::flows(&home).expect("reads").is_empty(), "the record is gone once arrived");
    let reply = app::cli_local::landed(&Ok(Done::Bridged(sent.clone()))).expect("a reply");
    assert!(format!("{reply:?}").contains(&sent.tx), "the command line answers the hash: {reply:?}");
}

#[test]
fn a_deposit_whose_record_is_lost_is_taken_back_by_scan_and_by_hash_and_a_failed_or_reverted_one_is_said() {
    if super::alone_in(module_path!(), "a_deposit_whose_record_is_lost_is_taken_back_by_scan_and_by_hash_and_a_failed_or_reverted_one_is_said") {
        return;
    }
    let (mut shell, world, _l1, _l2) = bench("found", true);
    let sent = match bridge(&mut shell, "0.1", false) {
        Ok(Done::Bridged(s)) => s,
        other => panic!("sent: {other:?}"),
    };
    let home = app::home::Home::bare(homes("found").join("home"));
    let lose = || std::fs::remove_file(app::bridge::path_of(&home)).expect("the record lost");
    lose();
    let (r, _, _, _) = rows(read(&mut shell, false, None));
    assert!(r.is_empty(), "a lost record shows nothing");
    world.lock().expect("world").logs = true;
    let (r, _, _, scanned) = rows(read(&mut shell, true, None));
    assert_eq!(r, vec![(State::Arriving, sent.tx.clone())], "guards a deposit taken back from the chain by scan; victim: one who deposits twice");
    assert_eq!(scanned.iter().map(|s| (s.chain, s.found, s.added)).collect::<Vec<_>>(), vec![(SEPOLIA, 1, 1)]);
    let (_, _, _, scanned) = rows(read(&mut shell, true, None));
    assert_eq!(scanned.iter().map(|s| (s.found, s.added)).collect::<Vec<_>>(), vec![(0, 0)], "a known deposit is not taken twice");
    lose();
    let (r, _, found, _) = rows(read(&mut shell, false, Some((SEPOLIA, sent.tx.to_ascii_uppercase().replacen("0X", "0x", 1)))));
    assert_eq!(r, vec![(State::Arriving, sent.tx.clone())], "guards a deposit taken back by its hash");
    assert!(found.is_some_and(|id| !id.is_empty()));
    let other = format!("0x{}", "ab".repeat(32));
    assert_eq!(refused(read(&mut shell, false, Some((SEPOLIA, other)))), Some(Known::BridgeFindKind), "guards a transaction of one's own that is no deposit");
    assert_eq!(refused(read(&mut shell, false, Some((SEPOLIA, format!("0x{}", "cd".repeat(32)))))), Some(Known::BridgeFindPending), "guards a hash the chain does not hold yet");
    world.lock().expect("world").l2 = L2::Failed;
    let (r, _, _, _) = rows(read(&mut shell, false, None));
    assert_eq!(r, vec![(State::Failed, sent.tx.clone())], "guards an execution reverted on OP Sepolia said failed");
    lose();
    {
        let mut w = world.lock().expect("world");
        w.reverted = true;
        w.logs = false;
    }
    assert_eq!(refused(bridge(&mut shell, "0.1", false)), Some(Known::BridgeReverted), "guards a deposit reverted on Sepolia said so");
    assert!(app::bridge::flows(&home).expect("reads").is_empty(), "a reverted deposit leaves no record");
    #[cfg(unix)]
    {
        world.lock().expect("world").reverted = false;
        let before = world.lock().expect("world").sent.len();
        let dir = app::bridge::path_of(&home).parent().expect("the record's folder").to_path_buf();
        let keep = std::fs::metadata(&dir).expect("the folder").permissions();
        let mut shut = keep.clone();
        std::os::unix::fs::PermissionsExt::set_mode(&mut shut, 0o555);
        std::fs::set_permissions(&dir, shut).expect("the folder shut");
        let unsaved = refused(bridge(&mut shell, "0.2", false));
        std::fs::set_permissions(&dir, keep).expect("the folder open again");
        assert_eq!(unsaved, Some(Known::BridgeUnsaved), "guards a record that cannot be written; victim: one whose deposit goes out unrecorded");
        assert_eq!(world.lock().expect("world").sent.len(), before, "nothing broadcast without the record");
    }
}

fn window(shell: app::shell::Shell, steps: &[app::window::BridgeStep], between: &mut dyn FnMut(usize)) -> (app::shell::Shell, Vec<app::window::BridgeFrame>) {
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    app::window::probe_bridge(&ctx, shell, steps, between, 1180.0, 1600.0)
}

fn human(k: Known) -> String {
    Fault::known(k, String::new()).human().to_string()
}

#[test]
fn the_deposit_sheet_says_its_own_trial_and_send_failures_once_inside_and_raises_no_notice() {
    use app::window::BridgeStep as S;
    if super::alone_in(module_path!(), "the_deposit_sheet_says_its_own_trial_and_send_failures_once_inside_and_raises_no_notice") {
        return;
    }
    app::lang::set(app::lang::Lang::Zh);
    let (shell, world, _l1, _l2) = bench("sheet", true);
    let fee = app::lang::t(app::lang::Key::BridgeFee).to_string();
    let steps = [S::Open(SEPOLIA, OP_SEPOLIA), S::Type("0".into()), S::Type("abc".into()), S::Type("0.1".into()), S::Type("5".into()), S::All, S::Type("0.1".into()), S::Go];
    let w = world.clone();
    let (shell, frames) = window(shell, &steps, &mut |i| {
        let mut g = w.lock().expect("world");
        match i {
            5 => g.balance = "\"0x1\"".into(),
            6 => g.balance = ONE_ETH.into(),
            7 => g.down = true,
            _ => {}
        }
    });
    let frames = &frames[1..];
    let zero = human(Known::BridgeZero);
    assert!(frames[1].drawn.contains(&zero), "the sheet says a zero amount: {:?}", frames[1].drawn);
    for (i, f) in frames.iter().enumerate() {
        assert!(f.open, "step {i}: the sheet stays open");
        assert!(f.toasts.is_empty(), "step {i}: the sheet's own failure raises no notice; victim: one typing an amount that starts with 0: {:?}", f.toasts);
    }
    for (i, f) in frames.iter().enumerate() {
        assert!(f.drawn.contains(&fee), "step {i}: the fee row stays so the amount field does not move: {:?}", f.drawn);
    }
    assert!(frames[4].drawn.contains(&human(Known::BridgeShort)), "an amount past the balance is said in the sheet");
    assert!(frames[5].drawn.contains(&human(Known::BridgeShort)), "all of a balance short of the fee is said in the sheet");
    let sent = shell.failed.get(&Kind::BridgeSend).map(|f| f.human().to_string()).expect("the send failed");
    assert!(frames[7].drawn.contains(&sent), "the send's failure is said in the sheet: {sent} {:?}", frames[7].drawn);
    assert!(world.lock().expect("world").sent.is_empty(), "nothing broadcast");
}

#[test]
fn the_copy_key_on_a_deposit_row_is_given_where_one_goes_to_look_and_answers_when_pressed() {
    use app::window::BridgeStep as S;
    if super::alone_in(module_path!(), "the_copy_key_on_a_deposit_row_is_given_where_one_goes_to_look_and_answers_when_pressed") {
        return;
    }
    app::lang::set(app::lang::Lang::Zh);
    let copied = app::lang::t(app::lang::Key::SaidCopied).to_string();
    let copy = app::lang::t(app::lang::Key::BridgeCopyTx).to_string();
    let (mut shell, world, _l1, _l2) = bench("copy", true);
    assert!(matches!(bridge(&mut shell, "0.1", false), Ok(Done::Bridged(_))), "sent");
    for (l2, keyed) in [(L2::Pending, false), (L2::Unfinished, true), (L2::Failed, true)] {
        world.lock().expect("world").l2 = l2;
        let (back, frames) = window(shell, &[S::Read, S::Copy], &mut |_| {});
        shell = back;
        assert_eq!(frames[1].drawn.contains(&copy), keyed, "the copy key on a row");
        assert_eq!(frames[2].toasts.contains(&copied), keyed, "a press of the copy key is answered; victim: one going to look the deposit up who cannot tell it was copied: {:?}", frames[2].toasts);
    }
}

#[test]
fn a_deposit_reverted_on_its_own_chain_after_the_send_is_said_once_and_an_arrival_as_before() {
    use app::window::BridgeStep as S;
    if super::alone_in(module_path!(), "a_deposit_reverted_on_its_own_chain_after_the_send_is_said_once_and_an_arrival_as_before") {
        return;
    }
    app::lang::set(app::lang::Lang::Zh);
    let (mut shell, world, _l1, _l2) = bench("late-revert", true);
    let sent = match bridge(&mut shell, "0.1", false) {
        Ok(Done::Bridged(s)) => s,
        other => panic!("sent: {other:?}"),
    };
    let said = human(Known::BridgeReverted);
    reverts(&world);
    let (shell, frames) = window(shell, &[S::Read], &mut |_| {});
    assert!(frames[0].toasts.contains(&said), "a deposit reverted on Sepolia after its send is said; victim: one who cannot tell if it arrived or vanished: {:?}", frames[0].toasts);
    assert!(!frames[1].toasts.contains(&said), "said once: {:?}", frames[1].toasts);
    let home = app::home::Home::bare(homes("late-revert").join("home"));
    assert!(app::bridge::flows(&home).expect("reads").is_empty(), "the record of {} is gone", sent.tx);
    drop(shell);
}

fn code_in(line: &str) -> Option<&str> {
    line.split(|c: char| !(c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit())).find(|w| w.len() > 3 && w.contains('_') && w.chars().next().is_some_and(|c| c.is_ascii_uppercase()))
}

fn unread_line(f: &app::window::BridgeFrame) -> Option<String> {
    let head = app::lang::t(app::lang::Key::BridgeUnreadNow).split("{0}").next().unwrap_or_default().to_string();
    f.drawn.iter().find(|d| d.starts_with(&head)).cloned()
}

fn host_of(n: &Node) -> String {
    n.url.trim_start_matches("http://").to_string()
}

#[test]
fn an_unread_deposit_row_says_why_in_words_and_carries_no_code() {
    use app::window::BridgeStep as S;
    if super::alone_in(module_path!(), "an_unread_deposit_row_says_why_in_words_and_carries_no_code") {
        return;
    }
    app::lang::set(app::lang::Lang::Zh);
    let (mut shell, world, l1, l2) = bench("unread-row", true);
    assert!(matches!(bridge(&mut shell, "0.1", false), Ok(Done::Bridged(_))), "sent");
    let forms: [(&str, fn(&mut World), Option<String>); 2] = [
        ("the target chain's node does not answer", |w| w.l2_down = true, Some(host_of(&l2))),
        ("a node answers what cannot be read", |w| w.l2_odd = true, None),
    ];
    for (form, set, reason) in forms {
        {
            let mut w = world.lock().expect("world");
            set(&mut w);
        }
        let (back, frames) = window(shell, &[S::Read], &mut |_| {});
        shell = back;
        let line = unread_line(&frames[1]).unwrap_or_else(|| panic!("{form}: the row says it could not be read: {:?}", frames[1].drawn));
        assert_eq!(code_in(&line), None, "{form}: no code on the row; victim: one looking at a deposit in flight while a node misses a beat: {line}");
        let said = line.split(" \u{b7} ").skip(1).collect::<Vec<_>>().join(" \u{b7} ");
        assert!(!said.trim().is_empty(), "{form}: the row carries a reason: {line}");
        if let Some(r) = &reason {
            assert!(line.contains(r.as_str()), "{form}: the reason names the node ({r}): {line}");
        }
        let mut w = world.lock().expect("world");
        (w.down, w.l2_down, w.l2_odd) = (false, false, false);
    }
    world.lock().expect("world").down = true;
    let (back, frames) = window(shell, &[S::Read], &mut |_| {});
    shell = back;
    world.lock().expect("world").down = false;
    let arriving = app::lang::t(app::lang::Key::BridgeArriving);
    assert_eq!(unread_line(&frames[1]), None, "the source chain's node does not answer: a deposit already included is judged on its target chain: {:?}", frames[1].drawn);
    assert!(frames[1].drawn.iter().any(|d| d.starts_with(arriving)) && frames[1].drawn.iter().all(|d| code_in(d).is_none()), "the source chain's node does not answer: the row keeps its state and no code: {:?} (l1 {})", frames[1].drawn, host_of(&l1));
    let home = app::home::Home::bare(homes("unread-row").join("home"));
    std::fs::write(app::bridge::path_of(&home), b"{\"flows\":7}").expect("the record spoilt");
    let (back, frames) = window(shell, &[S::Read], &mut |_| {});
    shell = back;
    let file = app::bridge::path_of(&home).display().to_string();
    let drawn = frames[1].drawn.join("\n");
    assert!(frames[1].drawn.iter().all(|d| code_in(d).is_none()), "the record unread: no code on the page: {drawn}");
    let line = unread_line(&frames[1]).unwrap_or_else(|| panic!("the record unread: the page says the deposits could not be read; victim: one whose record of deposits in flight is spoilt and who would see no deposits at all: {drawn}"));
    let lead: String = file.chars().take(24).collect();
    assert!(line.contains(&lead), "the record unread: the line names the file it could not read ({file}): {line}");
    drop(shell);
}

fn main_node(chain: u64, answer: impl Fn(&str, &str) -> Option<String> + Send + Sync + 'static) -> Node {
    node(move |method, body| {
        Reply::Result(match method {
            "eth_chainId" => format!("\"0x{chain:x}\""),
            "eth_blockNumber" => "\"0x2000\"".into(),
            "eth_getBlockByNumber" => "{\"baseFeePerGas\":\"0x3b9aca00\",\"number\":\"0x2000\",\"timestamp\":\"0x64\"}".into(),
            _ => answer(method, body).unwrap_or_else(|| "null".into()),
        })
    })
}

fn inbox_delivered(tx: &str, to: &str) -> String {
    let dest = to.trim_start_matches("0x").to_ascii_lowercase();
    format!(
        "{{\"address\":\"{}\",\"topics\":[\"{}\",\"0x{}\"],\"data\":\"0x{}{}{dest}{}{}\",\"blockNumber\":\"0x1ff0\",\"transactionHash\":\"{tx}\",\"transactionIndex\":\"0x0\",\"blockHash\":\"{BLOCK_HASH}\",\"logIndex\":\"0x3\",\"removed\":false}}",
        eb::TO_ARBITRUM.bridge.log.to_ascii_lowercase(),
        abi::hex_of(&abi::INBOX_MESSAGE_DELIVERED.topic0()),
        word(0x1234),
        word(32),
        word(52),
        word(TENTH),
        "0".repeat(24)
    )
}

fn op_initiated(me: &str, tx: &str) -> String {
    format!(
        "{{\"address\":\"{}\",\"topics\":[\"{}\",\"{}\",\"{}\"],\"data\":\"0x{}{}{}\",\"blockNumber\":\"0x1ff0\",\"transactionHash\":\"{tx}\",\"transactionIndex\":\"0x0\",\"blockHash\":\"{BLOCK_HASH}\",\"logIndex\":\"0x1\",\"removed\":false}}",
        eb::TO_OP.bridge.send.to_ascii_lowercase(),
        abi::hex_of(&abi::ETH_DEPOSIT_INITIATED.topic0()),
        topic(me),
        topic(me),
        word(TENTH),
        word(64),
        word(0)
    )
}

fn op_deposited(tx: &str) -> String {
    deposited(tx).replace(PORTAL, &eb::TO_OP.bridge.log.to_ascii_lowercase())
}

struct Routes {
    shell: app::shell::Shell,
    _nodes: Vec<Node>,
    op_tx: String,
    arb_tx: String,
    other_tx: String,
}

fn routes(name: &str, targets: &[u64]) -> Routes {
    vault_open();
    zikaron_anchor::patience::set_waits(Some(Duration::ZERO));
    let dir = homes(name);
    let _ = std::fs::remove_dir_all(&dir);
    let home = dir.join("home");
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let me = super::seated(&mut shell, &home).hex().to_ascii_lowercase();
    answers!(apply(&mut shell, Action::OpenHome { root: home.display().to_string() }), Applied::Homed { .. });
    let (op_tx, arb_tx, other_tx, plain_tx) = (format!("0x{}", "a1".repeat(32)), format!("0x{}", "a2".repeat(32)), format!("0x{}", "a3".repeat(32)), format!("0x{}", "ab".repeat(32)));
    let (o, a, x, k, m) = (op_tx.clone(), arb_tx.clone(), other_tx.clone(), plain_tx.clone(), me.clone());
    let l1 = main_node(1, move |method, body| {
        let p = first_param(body).to_ascii_lowercase();
        let lower = body.to_ascii_lowercase();
        Some(match method {
            "eth_getCode" => "\"0x6080\"".into(),
            "eth_getLogs" if lower.contains(&eb::TO_OP.bridge.send.to_ascii_lowercase()[2..]) => format!("[{}]", op_initiated(&m, &o)),
            "eth_getLogs" => "[]".into(),
            "eth_getTransactionReceipt" if p == o => receipt(&o, 1, &format!("{},{}", op_initiated(&m, &o), op_deposited(&o))),
            "eth_getTransactionReceipt" if p == a || p == x => receipt(&p, 1, &inbox_delivered(&p, &m)),
            "eth_getTransactionReceipt" if p == k => receipt(&k, 1, ""),
            "eth_getTransactionByHash" if [&o, &a, &x, &k].contains(&&p) => {
                let from = if p == x { format!("0x{}", "77".repeat(20)) } else { m.clone() };
                format!("{{\"hash\":\"{p}\",\"blockNumber\":\"0x1ff0\",\"from\":\"{from}\",\"input\":\"0x\",\"value\":\"0x{TENTH:x}\"}}")
            }
            _ => return None,
        })
    });
    let test = app::deploy::test_row().expect("the test row");
    shell.settings.put_write(1, test.registry_address(), 0x1000, vec![l1.url.clone()]);
    let mut nodes = vec![l1.clone()];
    for to in targets {
        let n = main_node(*to, |_, _| None);
        let mut c = zikaron_seal::ground::Chain::new(*to, zikaron_seal::ground::Standing::Watch, [0x22; 20], 1);
        c.nodes = vec![n.url.clone()];
        shell.settings.put_chain(c);
        nodes.push(n);
    }
    shell.endpoints = vec![app::chainx::Endpoint::at(1, l1.url.clone())];
    Routes { shell, _nodes: nodes, op_tx, arb_tx, other_tx }
}

#[test]
fn a_deposit_on_either_route_from_one_chain_is_taken_back_by_scan_and_by_hash() {
    if super::alone_in(module_path!(), "a_deposit_on_either_route_from_one_chain_is_taken_back_by_scan_and_by_hash") {
        return;
    }
    let mut r = routes("routes", &[eb::TO_OP.to, eb::TO_ARBITRUM.to]);
    let (_, _, _, scanned) = rows(read(&mut r.shell, true, None));
    assert_eq!(scanned.iter().map(|s| (s.chain, s.to)).collect::<Vec<_>>(), vec![(1, eb::TO_OP.to), (1, eb::TO_ARBITRUM.to)], "guards every route of the chain scanned; victim: one whose record is lost after depositing on the second route");
    assert_eq!(scanned.iter().map(|s| (s.found, s.added)).collect::<Vec<_>>(), vec![(1, 1), (0, 0)], "the first route's deposit taken back by scan");
    let (got, _, found, _) = rows(read(&mut r.shell, false, Some((1, r.arb_tx.clone()))));
    assert!(found.is_some_and(|id| !id.is_empty()), "guards a deposit on the second route found by its hash");
    let mut txs: Vec<String> = got.iter().map(|(_, tx)| tx.clone()).collect();
    txs.sort();
    assert_eq!(txs, vec![r.op_tx.clone(), r.arb_tx.clone()], "both deposits listed, one on each route");
    let home = app::home::Home::bare(homes("routes").join("home"));
    let on: Vec<(String, u64)> = app::bridge::flows(&home).expect("reads").iter().map(|f| (f.steps[0].tx.clone(), f.to)).collect();
    assert!(on.contains(&(r.arb_tx.clone(), eb::TO_ARBITRUM.to)), "the deposit kept on its own route: {on:?}");
    assert_eq!(refused(read(&mut r.shell, false, Some((1, format!("0x{}", "ab".repeat(32)))))), Some(Known::BridgeFindKind), "a transaction that is no deposit");
    assert_eq!(refused(read(&mut r.shell, false, Some((1, r.other_tx.clone())))), Some(Known::BridgeFindOther), "another's deposit");
    let mut one = routes("routes-one", &[eb::TO_OP.to]);
    assert_eq!(refused(read(&mut one.shell, false, Some((1, one.arb_tx.clone())))), Some(Known::BridgeNotHome), "guards a deposit to a chain the home does not read said so, not as no deposit");
    let (_, _, _, scanned) = rows(read(&mut one.shell, true, None));
    assert_eq!(scanned.iter().map(|s| (s.chain, s.to)).collect::<Vec<_>>(), vec![(1, eb::TO_OP.to)], "a route to a chain the home does not read is not scanned");
}

#[test]
fn a_deposit_after_a_reverted_one_really_sends_a_new_one() {
    if super::alone_in(module_path!(), "a_deposit_after_a_reverted_one_really_sends_a_new_one") {
        return;
    }
    let (mut shell, world, _l1, _l2) = bench("again", true);
    let first = match bridge(&mut shell, "0.1", false) {
        Ok(Done::Bridged(s)) => s,
        other => panic!("sent: {other:?}"),
    };
    world.lock().expect("world").sour = vec![first.tx.clone()];
    let (_, _, _, _) = rows(read(&mut shell, false, None));
    let home = app::home::Home::bare(homes("again").join("home"));
    assert!(app::bridge::flows(&home).expect("reads").is_empty(), "the late revert is judged and its record gone");
    for amount in ["0.1", "0.2"] {
        let before = world.lock().expect("world").sent.clone();
        let again = bridge(&mut shell, amount, false);
        let after = world.lock().expect("world").sent.clone();
        assert_eq!(after.len(), before.len() + 1, "{amount}: guards a new deposit broadcast after a late revert; victim: one retrying who is told the old revert again: {again:?}");
        match again {
            Ok(Done::Bridged(s)) => assert_eq!(Some(&s.tx), after.last(), "{amount}: the answer is the new deposit's own"),
            other => panic!("{amount}: sent anew: {other:?}"),
        }
        let last = after.last().cloned().unwrap_or_default();
        world.lock().expect("world").sour.push(last);
        let (_, _, _, _) = rows(read(&mut shell, false, None));
        assert!(app::bridge::flows(&home).expect("reads").is_empty(), "{amount}: its late revert judged");
    }
    world.lock().expect("world").reverted = true;
    let before = world.lock().expect("world").sent.len();
    assert_eq!(refused(bridge(&mut shell, "0.1", false)), Some(Known::BridgeReverted), "reverted on the spot");
    world.lock().expect("world").reverted = false;
    world.lock().expect("world").sour.clear();
    assert!(matches!(bridge(&mut shell, "0.1", false), Ok(Done::Bridged(_))), "after a revert on the spot, sent anew");
    assert_eq!(world.lock().expect("world").sent.len(), before + 2, "each try broadcast its own");
}

#[test]
fn closing_the_deposit_sheet_while_its_trial_runs_drops_that_trial_and_raises_no_notice() {
    use app::window::BridgeStep as S;
    if super::alone_in(module_path!(), "closing_the_deposit_sheet_while_its_trial_runs_drops_that_trial_and_raises_no_notice") {
        return;
    }
    app::lang::set(app::lang::Lang::Zh);
    let short = human(Known::BridgeShort);
    let (shell, world, _l1, _l2) = bench("dropped", true);
    let w = world.clone();
    let release = move |i: usize, at: usize| {
        let mut g = w.lock().expect("world");
        if i == 1 {
            g.hold = true;
        }
        if i == at {
            g.balance = "\"0x1\"".into();
            g.hold = false;
        }
    };
    let r = release.clone();
    let (shell, frames) = window(shell, &[S::Open(SEPOLIA, OP_SEPOLIA), S::Start("0.1".into()), S::Close, S::Read], &mut |i| r(i, 2));
    assert!(!frames[3].open, "closed");
    for (i, f) in frames.iter().enumerate().skip(3) {
        assert!(f.toasts.is_empty(), "frame {i}: guards a closed sheet's trial failing without a notice; victim: one who typed an amount and closed the sheet: {:?}", f.toasts);
    }
    world.lock().expect("world").balance = ONE_ETH.into();
    let r = release.clone();
    let (shell, frames) = window(shell, &[S::Open(SEPOLIA, OP_SEPOLIA), S::Start("0.1".into()), S::Reopen], &mut |i| r(i, 2));
    assert!(frames[3].open, "open again");
    assert!(frames[3].toasts.is_empty(), "the reopened sheet's old trial raises no notice: {:?}", frames[3].toasts);
    assert!(!frames[3].drawn.contains(&short), "the new sheet does not say the old trial's words: {:?}", frames[3].drawn);
    world.lock().expect("world").balance = ONE_ETH.into();
    drop(shell);
}

fn paid_to(raw_hex: &str) -> String {
    let raw = zikaron::hexfmt::decode(raw_hex).expect("raw hex");
    let items = zikaron_anchor::rlp::decode_all(&raw[1..]).and_then(|v| v.list().map(<[_]>::to_vec)).expect("a typed transaction");
    zikaron::hexfmt::encode(items[5].bytes().expect("its target"))
}

#[test]
fn a_deposit_to_base_is_offered_beside_the_others_priced_in_its_sheet_and_sent_to_bases_own_bridge() {
    use app::window::BridgeStep as S;
    if super::alone_in(module_path!(), "a_deposit_to_base_is_offered_beside_the_others_priced_in_its_sheet_and_sent_to_bases_own_bridge") {
        return;
    }
    app::lang::set(app::lang::Lang::En);
    for (from, others, base, route) in [(1u64, vec![eb::TO_OP, eb::TO_ARBITRUM], eb::TO_BASE, "Base official bridge"), (SEPOLIA, vec![eb::TO_OP_SEPOLIA], eb::TO_BASE_SEPOLIA, "Base Sepolia testnet official bridge")] {
        vault_open();
        zikaron_anchor::patience::set_waits(Some(Duration::ZERO));
        let dir = homes(&format!("base-{from}"));
        let _ = std::fs::remove_dir_all(&dir);
        let home = dir.join("home");
        let ctx = zikaron_ui::egui::Context::default();
        let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
        super::seated(&mut shell, &home);
        answers!(apply(&mut shell, Action::OpenHome { root: home.display().to_string() }), Applied::Homed { .. });
        let l1 = main_node(from, move |method, body| {
            Some(match method {
                "eth_feeHistory" => "{\"oldestBlock\":\"0x1ffe\",\"gasUsedRatio\":[0.5,0.25,0.125],\"reward\":[[\"0x5f5e100\"],[\"0x5f5e100\"],[\"0x5f5e100\"]]}".into(),
                "eth_estimateGas" => "\"0x30d40\"".into(),
                "eth_getBalance" => ONE_ETH.into(),
                "eth_getTransactionCount" => "\"0x0\"".into(),
                "eth_getCode" if first_param(body).eq_ignore_ascii_case(base.bridge.send) => "\"0x6080\"".into(),
                "eth_getCode" => "\"0x\"".into(),
                "eth_getLogs" => "[]".into(),
                "eth_sendRawTransaction" => format!("\"{}\"", hash_of(&first_param(body))),
                "eth_getTransactionReceipt" => receipt(&first_param(body), 1, ""),
                _ => return None,
            })
        });
        let test = app::deploy::test_row().expect("the test row");
        shell.settings.chains.clear();
        shell.settings.put_write(from, test.registry_address(), 0x1000, vec![l1.url.clone()]);
        let lanes: Vec<_> = others.iter().copied().chain([base]).collect();
        let mut nodes = Vec::new();
        for l in &lanes {
            let n = main_node(l.to, |_, _| None);
            let mut c = zikaron_seal::ground::Chain::new(l.to, zikaron_seal::ground::Standing::Watch, [0x22; 20], 1);
            c.nodes = vec![n.url.clone()];
            shell.settings.put_chain(c);
            nodes.push(n);
        }
        shell.endpoints = app::chainx::nodes_of(&shell.settings);
        let (shell, frames) = window(shell, &[S::Read, S::Open(from, base.to), S::Type("0.1".into()), S::Go], &mut |_| {});
        for l in &lanes {
            let key = app::lang::fill2(app::lang::Key::BridgeKey, "ETH", &app::readnets::chain_name(l.to, None));
            assert!(frames[1].drawn.contains(&key), "{from}: a key for each chain of the home the bridge goes to; victim: one with ETH on mainnet and none on Base to pay gas with: {key} {:?}", frames[1].drawn);
        }
        let priced = &frames[3];
        assert!(priced.open && priced.drawn.iter().any(|x| x == route) && priced.drawn.iter().any(|x| x == "Usually within 30 minutes"), "{from}: {:?}", priced.drawn);
        assert!(priced.drawn.iter().any(|x| x.starts_with("Available ")), "{from}: priced: {:?}", priced.drawn);
        let raws = l1.raws();
        assert_eq!(raws.iter().map(|r| paid_to(r)).collect::<Vec<_>>(), vec![base.bridge.send.to_ascii_lowercase()], "{from}: signed once, to Base's own bridge; victim: one whose ETH leaves through another chain's bridge");
        let kept = app::bridge::flows(&app::home::Home::bare(home)).expect("the record reads");
        assert_eq!(kept.iter().map(|f| (f.from, f.to)).collect::<Vec<_>>(), vec![(from, base.to)]);
        drop(shell);
    }
}
