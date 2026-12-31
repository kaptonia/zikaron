use std::cell::RefCell;
use std::collections::HashMap;

use zikaron_ethbridge::abi::{self, Call};
use zikaron_ethbridge::deposit::{self, Failed};
use zikaron_ethbridge::find;
use zikaron_ethbridge::judge::{self, Judged, State};
use zikaron_ethbridge::table::{self as eb, Flow};
use zikaron_ethbridge::{Book, Chains, Decimal, Log, Reads, Receipt, Said, Seen, Sender};

const ME: &str = "0x00000000000000000000000000000000000000a1";
const SENT: &str = "0x1111111111111111111111111111111111111111111111111111111111111111";

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn home_of(id: &str) -> Vec<String> {
    let list = std::fs::read(root().join("family-components.json")).expect("the component list");
    let list = zikaron::json::parse(&list).expect("the component list reads");
    let one = list.member("components").and_then(|c| c.as_arr()).expect("components").iter().find(|c| c.member("id").and_then(|x| x.as_str()) == Some(id)).expect("the component");
    one.member("home").and_then(|h| h.as_arr()).expect("home").iter().filter_map(|h| h.as_str().map(str::to_string)).collect()
}

fn code_only(s: &str) -> String {
    s.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n")
}

#[test]
fn the_eth_bridge_files_name_no_wallet_standard_or_cli_crate_no_cctp_or_swap_and_no_network_page_hook() {
    let home = home_of("eth-bridge");
    assert!(home.iter().any(|p| p.ends_with("crates/zikaron-ethbridge/src/judge.rs")), "the component's home: {home:?}");
    let me = "crates/zikaron-ethbridge/tests/ethbridge.rs";
    let banned = ["zikaron_wallet", "zikaron-wallet", "zikaron_standard", "zikaron-standard", "zikaron_cli", "zikaron-cli", "cctp", "CCTP", "Cctp", "swap", "Swap", "own_chain_gas_tail", "own_gas_row", "own_net_frame"];
    for p in home.iter().filter(|p| p.as_str() != me) {
        let text = code_only(&std::fs::read_to_string(root().join(p)).unwrap_or_else(|e| panic!("{p}: {e}")));
        for w in banned {
            assert!(!text.contains(w), "{p} names {w}: the component reaches the product only through its ports");
        }
    }
}

#[derive(Clone, Default)]
struct On {
    receipts: HashMap<String, Receipt>,
    values: HashMap<String, [u8; 32]>,
    logs: Vec<Seen>,
    logged_at: Option<u64>,
    logs_down: bool,
}

impl Reads for On {
    fn receipt(&self, tx: &str) -> Result<Option<Receipt>, Said> {
        Ok(self.receipts.get(tx).cloned())
    }
    fn value(&self, tx: &str) -> Result<Option<[u8; 32]>, Said> {
        Ok(self.values.get(tx).copied())
    }
    fn logs(&self, _at: &str, _topics: Vec<Vec<String>>, _index: usize, from: u64, to: u64) -> Result<Vec<Seen>, Said> {
        if self.logs_down {
            return Err(("E_CHAIN_UNREAD".to_string(), "range refused".to_string()));
        }
        match self.logged_at {
            Some(at) if at < from || at > to => Ok(Vec::new()),
            _ => Ok(self.logs.clone()),
        }
    }
}

#[derive(Default)]
struct Net(HashMap<u64, On>);

impl Chains for Net {
    type On = On;
    fn on(&self, chain: u64) -> Result<On, String> {
        self.0.get(&chain).cloned().ok_or_else(|| format!("no node for {chain}"))
    }
}

struct Dec;

impl Decimal for Dec {
    fn decimal(&self, word: &[u8; 32]) -> String {
        u128::from_be_bytes(word[16..].try_into().unwrap()).to_string()
    }
}

#[derive(Default)]
struct Kept(RefCell<Vec<Flow<()>>>);

impl Book for Kept {
    type X = ();
    fn flows(&self) -> Result<Vec<Flow<()>>, Said> {
        Ok(self.0.borrow().clone())
    }
    fn begin(&self, f: Flow<()>) -> Result<(), Said> {
        self.0.borrow_mut().push(f);
        Ok(())
    }
    fn change(&self, id: &str, f: &mut dyn FnMut(&mut Flow<()>)) -> Result<(), String> {
        let mut v = self.0.borrow_mut();
        let x = v.iter_mut().find(|x| x.id == id).ok_or_else(|| "gone".to_string())?;
        f(x);
        Ok(())
    }
    fn done(&self, id: &str) -> Result<(), String> {
        self.0.borrow_mut().retain(|x| x.id != id);
        Ok(())
    }
    fn found(&self, _step: &str, _tx: &str, f: Flow<()>) -> Result<(), Said> {
        self.0.borrow_mut().push(f);
        Ok(())
    }
}

fn word(n: u64) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[24..].copy_from_slice(&n.to_be_bytes());
    w
}

fn topic_of(a: &str) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[12..].copy_from_slice(&zikaron::hexfmt::decode(a).unwrap());
    w
}

fn op_landed(portal: &str, value: u64) -> Log {
    let mut opaque = Vec::new();
    opaque.extend_from_slice(&word(value));
    opaque.extend_from_slice(&word(value));
    opaque.extend_from_slice(&200_000u64.to_be_bytes());
    opaque.push(0);
    let mut data = word(32).to_vec();
    data.extend_from_slice(&word(opaque.len() as u64));
    data.extend_from_slice(&opaque);
    data.resize(data.len().div_ceil(32) * 32, 0);
    Log { address: portal.to_string(), topics: vec![abi::TRANSACTION_DEPOSITED.topic0(), topic_of(ME), topic_of(ME), [0u8; 32]], data, index: 3, block_hash: [7u8; 32] }
}

fn finalized(at: &str) -> Log {
    Log { address: at.to_string(), topics: vec![abi::finalized_topic(true)], data: Vec::new(), index: 0, block_hash: [0u8; 32] }
}

fn op_lane() -> eb::EthLane {
    eb::lane(1, 10).expect("mainnet to OP")
}

fn arrival_for(lane: &eb::EthLane, landed: &Log) -> String {
    let w = judge::way_of(lane);
    judge::arrival_of(&Receipt { status: 1, block: 9, logs: vec![landed.clone()] }, w.portal, w.kind).expect("the deposit is known")
}

#[test]
fn a_deposit_is_judged_from_signing_through_sent_to_gone_once_the_l2_finalizes_it() {
    let lane = op_lane();
    let landed = op_landed(lane.bridge.log, 5);
    let arrival = arrival_for(&lane, &landed);
    let book = Kept::default();
    let mut f: Flow<()> = eb::deposit("d1", 1, 10, ME, "5", 100);
    book.begin(f.clone()).unwrap();
    let mut net = Net::default();
    net.0.insert(1, On::default());
    net.0.insert(10, On::default());
    assert_eq!(judge::judge(&net, &book, 100, &mut f), Judged::At(State::Signing, None), "no deposit tx yet: still signing");
    eb::sent(&mut f, SENT);
    book.change("d1", &mut |x| eb::sent(x, SENT)).unwrap();
    assert_eq!(judge::judge(&net, &book, 100, &mut f), Judged::At(State::Sent, None), "no receipt yet: sent");
    assert_eq!(judge::judge(&net, &book, 100 + lane.expect_secs + 1, &mut f), Judged::At(State::Late, None), "past the lane's time: late");
    net.0.get_mut(&1).unwrap().receipts.insert(SENT.into(), Receipt { status: 1, block: 9, logs: vec![landed] });
    assert_eq!(judge::judge(&net, &book, 100, &mut f), Judged::At(State::Arriving, None), "the deposit landed, the L2 has not run it");
    assert_eq!(eb::step(&f, eb::STEP_ARRIVE).map(|s| s.tx.clone()), Some(arrival.clone()), "the arrival hash is kept on the record");
    assert_eq!(book.flows().unwrap()[0].steps, f.steps, "and in the book");
    net.0.get_mut(&10).unwrap().receipts.insert(arrival.clone(), Receipt { status: 1, block: 1, logs: Vec::new() });
    assert_eq!(judge::judge(&net, &book, 100, &mut f), Judged::At(State::Unfinished, None), "the L2 ran it but no finalize log");
    net.0.get_mut(&10).unwrap().receipts.insert(arrival, Receipt { status: 1, block: 1, logs: vec![finalized(lane.bridge.arrive.unwrap())] });
    assert_eq!(judge::judge(&net, &book, 100, &mut f), Judged::Gone, "finalized: the record leaves");
    assert!(book.flows().unwrap().is_empty());
}

#[test]
fn a_reverted_deposit_leaves_the_book_and_a_lane_not_in_the_table_is_said_as_such() {
    let book = Kept::default();
    let mut f: Flow<()> = eb::deposit("d2", 1, 10, ME, "5", 100);
    eb::sent(&mut f, SENT);
    book.begin(f.clone()).unwrap();
    let mut net = Net::default();
    let mut from = On::default();
    from.receipts.insert(SENT.into(), Receipt { status: 0, block: 9, logs: Vec::new() });
    net.0.insert(1, from);
    assert_eq!(judge::judge(&net, &book, 100, &mut f), Judged::Gone);
    assert!(book.flows().unwrap().is_empty(), "a reverted deposit moved nothing");
    let mut voided: Flow<()> = eb::deposit("d5", 1, 10, ME, "5", 100);
    eb::sent(&mut voided, "0x2222222222222222222222222222222222222222222222222222222222222222");
    eb::step_mut(&mut voided, eb::STEP_DEPOSIT).state = eb::FAILED.into();
    book.begin(voided.clone()).unwrap();
    assert_eq!(judge::judge(&net, &book, 100, &mut voided), Judged::Gone, "victim: one who gave up a stuck deposit and found the lane held by it for good");
    assert!(book.flows().unwrap().is_empty(), "a deposit given up moved nothing");
    let mut odd: Flow<()> = eb::deposit("d3", 1, 999, ME, "5", 100);
    assert_eq!(judge::judge(&net, &book, 100, &mut odd), Judged::NoLane);
    let mut unread: Flow<()> = eb::deposit("d4", 1, 10, ME, "5", 100);
    eb::sent(&mut unread, SENT);
    assert!(matches!(judge::judge(&Net::default(), &book, 100, &mut unread), Judged::At(State::Sent, Some((n, _))) if n == judge::E_FLOW_UNREAD), "no node: said, not dropped");
}

struct Wire {
    tx: Result<String, String>,
    noted: bool,
}

impl Sender for Wire {
    type Sent = String;
    type Fail = String;
    fn send(&self, _call: &Call, _value: &str, note: &dyn Fn(&str) -> Result<(), String>) -> Result<String, String> {
        if self.noted {
            note(SENT).unwrap();
        }
        self.tx.clone()
    }
    fn tx_of(&self, sent: &String) -> String {
        sent.clone()
    }
}

#[test]
fn a_send_keeps_the_record_with_its_hash_and_an_unsent_failure_leaves_no_record() {
    let lane = op_lane();
    let call = deposit::call_for(lane.bridge.kind, lane.bridge.send).expect("the call");
    assert_eq!(call.data[..4], abi::BRIDGE_ETH.selector());
    let book = Kept::default();
    let got = deposit::send(&book, &Wire { tx: Ok(SENT.into()), noted: false }, eb::deposit("s1", 1, 10, ME, "5", 1), &call, "5");
    assert_eq!(got.ok(), Some(SENT.to_string()));
    assert_eq!(eb::step(&book.flows().unwrap()[0], eb::STEP_DEPOSIT).map(|s| s.tx.clone()), Some(SENT.to_string()));
    assert!(deposit::in_flight(&book.flows().unwrap(), 1, 10), "one deposit in flight on this lane");
    let book = Kept::default();
    assert!(matches!(deposit::send(&book, &Wire { tx: Err("refused".into()), noted: false }, eb::deposit("s2", 1, 10, ME, "5", 1), &call, "5"), Err(Failed::Send(_))));
    assert!(book.flows().unwrap().is_empty(), "never sent: no record left behind");
    let book = Kept::default();
    let _ = deposit::send(&book, &Wire { tx: Err("cut after the node took it".into()), noted: true }, eb::deposit("s3", 1, 10, ME, "5", 1), &call, "5");
    assert_eq!(book.flows().unwrap().len(), 1, "a hash was noted: the record stays to be judged");
}

#[test]
fn a_deposit_is_taken_back_from_the_chain_by_scan_and_by_hash_into_the_same_record() {
    let lane = op_lane();
    let landed = op_landed(lane.bridge.log, 5);
    let arrival = arrival_for(&lane, &landed);
    let initiated = Log { address: lane.bridge.send.to_string(), topics: vec![abi::ETH_DEPOSIT_INITIATED.topic0(), topic_of(ME), topic_of(ME)], data: word(5).to_vec(), index: 1, block_hash: [7u8; 32] };
    let token_only = Receipt { status: 1, block: 9, logs: vec![landed.clone()] };
    let receipt = Receipt { status: 1, block: 9, logs: vec![initiated, landed] };
    let mut from = On::default();
    from.receipts.insert(SENT.into(), receipt.clone());
    from.values.insert(SENT.into(), word(5));
    let mut amount = [0u8; 32];
    amount[31] = 5;
    from.logs = vec![Seen { tx: SENT.into(), data: amount.to_vec() }];
    let mut net = Net::default();
    net.0.insert(1, from.clone());
    net.0.insert(10, On::default());
    let book = Kept::default();
    assert_eq!(find::scan_lane(&from, &net, &book, &Dec, &lane, ME, 0, 10, &[], 50), Ok((1, 1)));
    let scanned = book.flows().unwrap().remove(0);
    let by_hash: Flow<()> = find::find_one(&from, &Dec, &lane, &receipt, ME, SENT, 50).unwrap().expect("known by its hash");
    let token: Option<Flow<()>> = find::find_one(&from, &Dec, &lane, &token_only, ME, SENT, 50).unwrap();
    assert!(token.is_none(), "victim: one who looks up a coin deposit through the same portal and gets an ETH record that blocks the lane");
    for f in [&scanned, &by_hash] {
        assert_eq!((f.kind.as_str(), f.from, f.to, f.amount.as_str(), f.key.as_str()), (eb::KIND, 1, 10, "5", ME));
        assert_eq!(eb::step(f, eb::STEP_DEPOSIT).map(|s| (s.tx.clone(), s.state.clone())), Some((SENT.to_string(), eb::LANDED.to_string())));
        assert_eq!(eb::step(f, eb::STEP_ARRIVE).map(|s| s.tx.clone()), Some(arrival.clone()));
    }
    assert_eq!(find::scan_lane(&from, &net, &book, &Dec, &lane, ME, 0, 10, &[scanned], 50), Ok((0, 0)), "a known deposit is not taken twice");
}

struct Here {
    signing: bool,
    pending: bool,
}

impl zikaron_ethbridge::steps::Unsigned for Here {
    fn signing_here(&self, _id: &str) -> bool {
        self.signing
    }
    fn pending(&self, _chain: u64, _from: &str) -> bool {
        self.pending
    }
}

#[test]
fn a_record_left_without_its_transaction_waits_is_numbered_from_the_chain_or_is_dropped() {
    use zikaron_ethbridge::steps::{settle, Settled};
    let lane = op_lane();
    let landed = op_landed(lane.bridge.log, 5);
    let arrival = arrival_for(&lane, &landed);
    let initiated = Log { address: lane.bridge.send.to_string(), topics: vec![abi::ETH_DEPOSIT_INITIATED.topic0(), topic_of(ME), topic_of(ME)], data: word(5).to_vec(), index: 1, block_hash: [7u8; 32] };
    let mut from = On::default();
    from.receipts.insert(SENT.into(), Receipt { status: 1, block: 9, logs: vec![initiated, landed] });
    from.logs = vec![Seen { tx: SENT.into(), data: word(5).to_vec() }];
    let mut net = Net::default();
    net.0.insert(1, from);
    net.0.insert(10, On::default());
    let f: Flow<()> = eb::deposit("u1", 1, 10, ME, "5", 1);
    let quiet = Here { signing: false, pending: false };
    assert_eq!(settle(&net, &Dec, &Here { signing: true, pending: false }, &f, &[], Some(100), 100), Settled::Wait, "being signed in this process: left alone");
    assert_eq!(settle(&net, &Dec, &Here { signing: false, pending: true }, &f, &[], Some(100), 100), Settled::Wait, "a send without its receipt yet: wait a round");
    match settle(&net, &Dec, &quiet, &f, &[], Some(100), 100) {
        Settled::Fill(x) => {
            assert_eq!(x.id, "u1", "the same record, numbered");
            assert_eq!(eb::step(&x, eb::STEP_DEPOSIT).map(|s| s.tx.clone()), Some(SENT.to_string()), "victim: one whose deposit went out while the program died, kept signing forever");
            assert_eq!(eb::step(&x, eb::STEP_ARRIVE).map(|s| s.tx.clone()), Some(arrival));
        }
        other => panic!("the deposit on the chain numbers the record: {other:?}"),
    }
    let owned: Flow<()> = find::recognized("other", &lane, ME, "5", SENT, String::new(), 1);
    assert_eq!(settle(&net, &Dec, &quiet, &f, &[owned], Some(100), 100), Settled::Drop, "a deposit another record holds is not taken: nothing of this one went out");
    assert_eq!(settle(&net, &Dec, &quiet, &Flow::<()> { kind: "another-kind".into(), ..f.clone() }, &[], Some(100), 100), Settled::Drop, "a kind this component does not scan: dropped once nothing is signing or pending");
    assert_eq!(settle(&net, &Dec, &quiet, &f, &[], None, 100), Settled::Wait, "the head unread: wait rather than drop");
    let mut started = f.clone();
    eb::sent(&mut started, SENT);
    assert_eq!(settle(&net, &Dec, &quiet, &started, &[], Some(100), 100), Settled::Wait, "a record with its transaction is judged on the chain, not settled");
}

fn bytes_of(h: &str) -> Vec<u8> {
    zikaron::hexfmt::decode(h).unwrap()
}

fn passed(w: &zikaron_ethbridge::withdraw::Withdrawal) -> Log {
    let mut data = Vec::new();
    data.extend_from_slice(&w.value);
    data.extend_from_slice(&w.gas_limit);
    data.extend_from_slice(&word(128));
    data.extend_from_slice(&w.hash());
    data.extend_from_slice(&word(0));
    let mut t = [0u8; 32];
    t[12..].copy_from_slice(&w.sender);
    Log { address: eb::OP_WITHDRAW.passer.to_string(), topics: vec![zikaron_ethbridge::withdraw::MESSAGE_PASSED.topic0(), w.nonce, t, t], data, index: 0, block_hash: [0; 32] }
}

struct Portal {
    proven: std::cell::Cell<bool>,
    claimable: std::cell::Cell<bool>,
}

const GAME: &str = "0x00000000000000000000000000000000000000c3";

impl zikaron_ethbridge::withdraw::Proves for Portal {
    fn l1_call(&self, at: &str, data: &[u8]) -> Result<Vec<u8>, Said> {
        self.l1_answer(at, data)?.ok_or_else(|| ("E_CHAIN_EXECUTION".to_string(), "reverted".to_string()))
    }
    fn l1_answer(&self, _at: &str, data: &[u8]) -> Result<Option<Vec<u8>>, Said> {
        use zikaron_ethbridge::withdraw as wd;
        let s = &data[..4];
        let w = |n: u64| Some(word(n).to_vec());
        let a = |x: &str| Some(topic_of(x).to_vec());
        Ok(if s == wd::FACTORY.selector() {
            a("0x00000000000000000000000000000000000000f1")
        } else if s == wd::REGISTRY.selector() {
            a("0x00000000000000000000000000000000000000f2")
        } else if s == wd::GAME_TYPE.selector() {
            w(0)
        } else if s == wd::MATURITY.selector() {
            w(604_800)
        } else if s == wd::FINALITY.selector() {
            w(302_400)
        } else if s == wd::PAUSED.selector() || s == wd::FINALIZED.selector() {
            w(0)
        } else if s == wd::PROVEN.selector() {
            Some(if self.proven.get() { [topic_of(GAME), word(1_000)].concat() } else { [word(0), word(0)].concat() })
        } else if s == wd::CHECK.selector() {
            if self.claimable.get() { Some(Vec::new()) } else { None }
        } else if s == wd::PROPER.selector() || s == wd::RESPECTED.selector() {
            w(1)
        } else if s == wd::STATUS.selector() {
            w(2)
        } else if s == wd::GAME_COUNT.selector() {
            w(1)
        } else if s == wd::GAME_AT.selector() {
            Some([word(0), word(10), topic_of(GAME)].concat())
        } else if s == wd::L2_BLOCK.selector() {
            w(50)
        } else if s == wd::ROOT.selector() {
            w(7)
        } else {
            None
        })
    }
    fn l1_now(&self) -> Result<u64, Said> {
        Ok(2_000)
    }
    fn l2_head(&self) -> Result<u64, Said> {
        Ok(60)
    }
    fn l2_header(&self, _n: u64) -> Result<(Vec<(String, String)>, [u8; 32]), Said> {
        Err(("E_CHAIN_UNREAD".into(), "no header".into()))
    }
    fn l2_proof(&self, node: usize, _addr: &str, _slot: &[u8; 32], _n: u64) -> Option<(String, Result<(Vec<Vec<u8>>, Vec<Vec<u8>>), Said>)> {
        (node == 0).then(|| ("portal".to_string(), Err(("E_CHAIN_UNREAD".into(), "no proof".into()))))
    }
    fn l1_cost(&self, gas: u64) -> Result<u128, Said> {
        Ok(2 * u128::from(gas))
    }
    fn l1_balance(&self, _who: &str) -> Result<u128, Said> {
        Ok(2_000_000)
    }
    fn l1_code(&self, _who: &str) -> Result<bool, Said> {
        Ok(false)
    }
    fn l1_limit(&self, _from: &str, _call: &Call) -> Result<Result<u64, String>, Said> {
        Ok(if self.claimable.get() { Ok(90_000) } else { Err("reverted".into()) })
    }
}

#[test]
fn a_withdrawal_is_judged_from_its_start_to_claimable_and_taken_back_when_its_start_lost_its_hash() {
    use zikaron_ethbridge::steps::{self as ws, Judged as W, State as S};
    use zikaron_ethbridge::withdraw::Withdrawal;
    let me20: [u8; 20] = bytes_of(ME).try_into().unwrap();
    let w = Withdrawal { nonce: word(3), sender: me20, target: me20, value: word(5), gas_limit: word(100_000), data: Vec::new() };
    let tx = "0x3333333333333333333333333333333333333333333333333333333333333333";
    let p = Portal { proven: std::cell::Cell::new(false), claimable: std::cell::Cell::new(false) };
    let poor = Portal { proven: std::cell::Cell::new(false), claimable: std::cell::Cell::new(false) };
    struct Poor<'a>(&'a Portal);
    impl zikaron_ethbridge::withdraw::Proves for Poor<'_> {
        fn l1_call(&self, at: &str, d: &[u8]) -> Result<Vec<u8>, Said> { self.0.l1_call(at, d) }
        fn l1_answer(&self, at: &str, d: &[u8]) -> Result<Option<Vec<u8>>, Said> { self.0.l1_answer(at, d) }
        fn l1_now(&self) -> Result<u64, Said> { self.0.l1_now() }
        fn l2_head(&self) -> Result<u64, Said> { self.0.l2_head() }
        fn l2_header(&self, n: u64) -> Result<(Vec<(String, String)>, [u8; 32]), Said> { self.0.l2_header(n) }
        fn l2_proof(&self, i: usize, a: &str, s: &[u8; 32], n: u64) -> Option<(String, Result<(Vec<Vec<u8>>, Vec<Vec<u8>>), Said>)> { self.0.l2_proof(i, a, s, n) }
        fn l1_cost(&self, g: u64) -> Result<u128, Said> { self.0.l1_cost(g) }
        fn l1_balance(&self, _who: &str) -> Result<u128, Said> { Ok(1_999_999) }
        fn l1_code(&self, who: &str) -> Result<bool, Said> { self.0.l1_code(who) }
        fn l1_limit(&self, f: &str, c: &Call) -> Result<Result<u64, String>, Said> { self.0.l1_limit(f, c) }
    }
    assert_eq!(ws::check(&Poor(&poor), &eb::OP_WITHDRAW, ME, false).err().map(|e| e.0), Some(ws::E_FLOW_L1_SHORT.to_string()), "victim: one who starts on OP and finds mainnet cannot pay to prove or claim");

    let book = Kept::default();
    let mut f: Flow<()> = eb::withdraw("w1", eb::KIND_ETH_WITHDRAW, 10, 1, ME, eb::COIN_NATIVE, "5", 100);
    book.begin(f.clone()).unwrap();
    let mut net = Net::default();
    net.0.insert(10, On::default());
    net.0.insert(1, On::default());
    assert_eq!(ws::judge(&p, &net, &book, 100, &mut f), W::At(S::Signing, None));
    eb::step_sent(&mut f, eb::STEP_INITIATE, tx);
    book.change("w1", &mut |x| eb::step_sent(x, eb::STEP_INITIATE, tx)).unwrap();
    assert_eq!(ws::judge(&p, &net, &book, 100, &mut f), W::At(S::Sent, None), "no receipt yet");
    net.0.get_mut(&10).unwrap().receipts.insert(tx.into(), Receipt { status: 1, block: 40, logs: vec![passed(&w)] });
    f.put(eb::KEEP_L2_TIME, "1500");
    book.change("w1", &mut |x| x.put(eb::KEEP_L2_TIME, "1500")).unwrap();
    assert_eq!(ws::judge(&p, &net, &book, 100, &mut f), W::At(S::Provable, None), "landed, a game covers it");
    assert_eq!(f.kept(eb::KEEP_HASH), Some(abi::hex_of(&w.hash()).as_str()), "the withdrawal is kept from its OP receipt");
    p.proven.set(true);
    assert_eq!(ws::judge(&p, &net, &book, 100, &mut f), W::At(S::Proven, None), "proven, the wait runs");
    p.claimable.set(true);
    assert_eq!(ws::judge(&p, &net, &book, 100, &mut f), W::At(S::Finalizable, None), "victim: one who waited seven days and is never told the claim is open");
    let next = ws::next(&p, &book, &mut f, S::Finalizable, ME).expect("the claim builds");
    assert_eq!((next.step, next.floor), (eb::STEP_FINALIZE, 90_000));

    let lost: Flow<()> = eb::withdraw("w2", eb::KIND_ETH_WITHDRAW, 10, 1, ME, eb::COIN_NATIVE, "5", 100);
    let mut on = On::default();
    on.receipts.insert(tx.into(), Receipt { status: 1, block: 40, logs: vec![passed(&w)] });
    on.logs = vec![Seen { tx: tx.into(), data: Vec::new() }];
    let mut net = Net::default();
    net.0.insert(10, on);
    match ws::settle(&net, &Dec, &Here { signing: false, pending: false }, &lost, &[], Some(100), 100) {
        ws::Settled::Fill(x) => assert_eq!((x.id.as_str(), eb::step(&x, eb::STEP_INITIATE).map(|s| s.tx.clone())), ("w2", Some(tx.to_string())), "the withdrawal that went out is numbered, not dropped"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_send_answered_with_a_hash_another_record_holds_leaves_one_record_for_it() {
    let lane = op_lane();
    let call = deposit::call_for(lane.bridge.kind, lane.bridge.send).expect("the call");
    let book = Kept::default();
    let mut first: Flow<()> = eb::withdraw("w1", eb::KIND_ETH_WITHDRAW, 10, 1, ME, eb::COIN_NATIVE, "5", 1);
    eb::step_sent(&mut first, eb::STEP_INITIATE, SENT);
    book.begin(first).unwrap();
    let again = deposit::send_step(&book, &Wire { tx: Ok(SENT.into()), noted: false }, eb::withdraw("w2", eb::KIND_ETH_WITHDRAW, 10, 1, ME, eb::COIN_NATIVE, "5", 2), eb::STEP_INITIATE, &call, "5");
    assert_eq!(again.ok(), Some(SENT.to_string()), "the earlier send is the answer");
    let ids: Vec<String> = book.flows().unwrap().into_iter().map(|f| f.id).collect();
    assert_eq!(ids, vec!["w1".to_string()], "victim: one who sent a withdrawal again after a wait ran out and sees two in flight for one transaction");
}

#[test]
fn an_op_withdrawal_left_without_its_transaction_is_looked_for_since_its_birth_and_numbered_however_late_the_program_reopens() {
    use zikaron_ethbridge::steps::{settle, Settled};
    let tx = "0x00000000000000000000000000000000000000000000000000000000000000a1";
    let head = 1_000_000u64;
    let now = 1_800_000_000u64;
    let me20: [u8; 20] = bytes_of(ME).try_into().unwrap();
    let w = zikaron_ethbridge::withdraw::Withdrawal { nonce: word(3), sender: me20, target: me20, value: word(5), gas_limit: word(100_000), data: Vec::new() };
    let net_with = |at: Option<u64>, down: bool| {
        let mut on = On::default();
        on.receipts.insert(tx.into(), Receipt { status: 1, block: at.unwrap_or(1), logs: vec![passed(&w)] });
        on.logs = if at.is_some() { vec![Seen { tx: tx.into(), data: Vec::new() }] } else { Vec::new() };
        on.logged_at = at;
        on.logs_down = down;
        let mut net = Net::default();
        net.0.insert(10, on);
        net.0.insert(1, On::default());
        net
    };
    let quiet = Here { signing: false, pending: false };
    for (born_ago, sent_back, victim) in [
        (5 * 3_600u64, 9_000u64, "one on OP who reopened the program five hours after signing, past a fixed day of mainnet blocks"),
        (3 * 86_400, 100_000, "one on OP who reopened the program three days after signing"),
    ] {
        let lost: Flow<()> = eb::withdraw("w9", eb::KIND_ETH_WITHDRAW, 10, 1, ME, eb::COIN_NATIVE, "5", now - born_ago);
        match settle(&net_with(Some(head - sent_back), false), &Dec, &quiet, &lost, &[], Some(head), now) {
            Settled::Fill(x) => assert_eq!(eb::step(&x, eb::STEP_INITIATE).map(|s| s.tx.clone()), Some(tx.to_string()), "victim: {victim}"),
            other => panic!("victim: {victim}, whose withdrawal record would be dropped while it stands on the chain: {other:?}"),
        }
        assert_eq!(settle(&net_with(None, false), &Dec, &quiet, &lost, &[], Some(head), now), Settled::Drop, "nothing went out since its birth: dropped, the entrance lit again");
        assert_eq!(settle(&net_with(Some(head - sent_back), true), &Dec, &quiet, &lost, &[], Some(head), now), Settled::Wait, "the stretch since its birth unread: wait, the record kept");
    }
    let unborn: Flow<()> = eb::withdraw("w0", eb::KIND_ETH_WITHDRAW, 10, 1, ME, eb::COIN_NATIVE, "5", 0);
    assert_eq!(settle(&net_with(None, false), &Dec, &quiet, &unborn, &[], Some(head), now), Settled::Wait, "a record whose birth is not known is never judged gone");
}

