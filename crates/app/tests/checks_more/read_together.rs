use super::send_gates::{chain, node, Node, Reply, PLENTY};
use std::sync::{Arc, Condvar, Mutex};

const FAST: u64 = 31_337;
const SLOW: u64 = 31_338;
const WATCHED: u64 = 10;

struct Gate(Arc<(Mutex<bool>, Condvar)>);

impl Gate {
    fn shut() -> Gate {
        Gate(Arc::new((Mutex::new(false), Condvar::new())))
    }

    fn open(&self) {
        let (m, c) = &*self.0;
        *m.lock().unwrap_or_else(|e| e.into_inner()) = true;
        c.notify_all();
    }

    fn wait(g: &Arc<(Mutex<bool>, Condvar)>) {
        let (m, c) = &**g;
        let mut open = m.lock().unwrap_or_else(|e| e.into_inner());
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !*open && std::time::Instant::now() < until {
            open = c.wait_timeout(open, std::time::Duration::from_millis(50)).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
}

fn on_chain(id: u64, m: &str, b: &str) -> Reply {
    match m {
        "eth_chainId" => Reply::Result(format!("\"0x{id:x}\"")),
        _ => chain(m, b, PLENTY),
    }
}

fn held_back(gate: &Gate) -> Node {
    let g = gate.0.clone();
    node(move |m, b| {
        Gate::wait(&g);
        on_chain(SLOW, m, b)
    })
}

fn ground() -> app::auditx::Ground {
    let sites = zikaron_anchor::revoke::Sites::default();
    app::auditx::Ground {
        chain: FAST,
        registry: app::key::Address([0x11; 20]),
        from_block: 0,
        to_block: 0,
        senders: vec![format!("0x{}", "22".repeat(20))],
        earlier: vec![app::auditx::Window { chain: SLOW, registry: app::key::Address([0x12; 20]), from_block: 0, to_block: 0, sites }],
        sites,
    }
}

fn chains_in(fragment: &zikaron::json::Value) -> Vec<u64> {
    let mut out: Vec<u64> = match fragment.member("basis").and_then(|b| b.member("chains")) {
        Some(zikaron::json::Value::Arr(xs)) => xs.iter().filter_map(|w| match w.member("chainId") {
            Some(zikaron::json::Value::Int(c)) => Some(*c),
            _ => None,
        }).collect(),
        _ => Vec::new(),
    };
    out.sort_unstable();
    out.dedup();
    out
}

#[test]
fn a_chain_read_first_lands_first_and_the_whole_once_the_slow_one_answers_is_the_same_as_read_at_once() {
    let fast = node(|m, b| on_chain(FAST, m, b));
    let gate = Gate::shut();
    let slow = held_back(&gate);
    let eps = vec![app::chainx::Endpoint::at(FAST, fast.url.clone()), app::chainx::Endpoint::at(SLOW, slow.url.clone())];
    let g = ground();
    let mut parts: Vec<(Vec<u64>, Vec<u64>, Vec<u64>)> = Vec::new();
    let whole = app::widex::scan_landing(Some((&eps, &g)), &[], &g.senders, app::widex::Ask::First, &zikaron_anchor::scan::Pick::All, &mut |p| {
        parts.push((chains_in(&p.wide.fragment), p.reading.to_vec(), p.unread.iter().map(|m| m.chain_id).collect()));
        gate.open();
    })
    .unwrap_or_else(|f| panic!("read: {}", f.evidence()));
    assert_eq!(parts, vec![(vec![FAST], vec![SLOW], vec![SLOW])], "the fast chain landed alone while the slow one was still held, and that one stands unread in the part");
    assert_eq!(chains_in(&whole.fragment), vec![FAST, SLOW], "the whole covers both once the slow one answers");
    assert!(whole.missed.is_empty(), "nothing missed: {:?}", whole.missed);
    let at_once = app::widex::scan(Some((&eps, &g)), &[], &g.senders, app::widex::Ask::First).unwrap_or_else(|f| panic!("read again: {}", f.evidence()));
    assert_eq!(whole.fragment, at_once.fragment, "the whole is the same as a read with nothing held back");
    assert_eq!((whole.anchors, whole.missed.len()), (at_once.anchors, at_once.missed.len()));
}

#[test]
fn a_watched_chain_failing_its_gate_and_an_earlier_chain_not_answering_are_each_missed_by_name() {
    let fast = node(|m, b| on_chain(FAST, m, b));
    let closed = node(|_, _| Reply::Close);
    let other_code = node(|m, b| match m {
        "eth_chainId" => Reply::Result(format!("\"0x{WATCHED:x}\"")),
        "eth_getCode" => Reply::Result("\"0x60\"".into()),
        _ => chain(m, b, PLENTY),
    });
    let eps = vec![app::chainx::Endpoint::at(FAST, fast.url.clone()), app::chainx::Endpoint::at(SLOW, closed.url.clone())];
    let g = ground();
    let net = app::readnets::Net { chain_id: WATCHED, registry: app::key::Address([0x13; 20]), from_block: 5, nodes: vec![other_code.url.clone()], name: Some("看".into()), sites: zikaron_anchor::revoke::Sites::default() };
    let w = app::widex::scan(Some((&eps, &g)), &[net], &g.senders, app::widex::Ask::First).unwrap_or_else(|f| panic!("read: {}", f.evidence()));
    let missed: Vec<(u64, app::widex::Reading)> = w.missed.iter().map(|m| (m.chain_id, m.reading)).collect();
    assert_eq!(missed, vec![(WATCHED, app::widex::Reading::Fingerprint), (SLOW, app::widex::Reading::Down)], "each chain not read, with what became of it");
    assert_eq!(chains_in(&w.fragment), vec![FAST], "the chain read still counts");
}

#[test]
fn a_record_kit_row_found_on_no_chain_read_is_unread_only_while_a_chain_went_unread() {
    let missed = vec![app::widex::Missed { chain_id: WATCHED, registry: app::key::Address([0x13; 20]), from_block: 0, name: "看".into(), reading: app::widex::Reading::Down, nodes: 1 }];
    let review = || -> Result<app::verifyx::AnchorReview, String> { Ok(app::verifyx::AnchorReview { anchors: 1, asked: 1, unanchored: vec!["0xab".into()], anchored: 1, unread: Vec::new() }) };
    let mut all_read = review();
    app::verifyx::unread_where_missed(false, &mut all_read, &mut [], &mut []);
    assert_eq!(all_read.as_ref().map(|r| (r.anchored, r.unanchored.len(), r.unread.len())), Ok((1, 1, 0)), "every chain read: not anchored stays not anchored");
    let mut one_unread = review();
    app::verifyx::unread_where_missed(!missed.is_empty(), &mut one_unread, &mut [], &mut []);
    assert_eq!(one_unread.as_ref().map(|r| (r.anchored, r.unanchored.len(), r.unread.len())), Ok((1, 0, 1)), "a chain went unread: the row found nowhere is unread, the anchored one stays anchored");
}

#[test]
fn the_chain_readings_land_for_each_chain_of_the_home() {
    super::vault_open();
    let dir = std::env::temp_dir().join(format!("zk-reads-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let home = app::home::Home::open_or_create(&dir).expect("a home");
    shell.lock = Some(app::lock::take(&home).expect("the lock"));
    shell.home = Some(home);
    let answering = node(|m, b| match m {
        "eth_getCode" => Reply::Result("\"0x60\"".into()),
        _ => on_chain(FAST, m, b),
    });
    let closed = node(|_, _| Reply::Close);
    shell.settings.put_write(FAST, app::key::Address([0x11; 20]), 0, vec![answering.url.clone()]);
    shell.settings.put_chain(zikaron_seal::ground::Chain { chain_id: WATCHED, standing: zikaron_seal::ground::Standing::Watch, name: None, registry: [0x13; 20], from_block: 0, revocations: Some([0x44; 20]), book: Some([0x55; 20]), nodes: vec![closed.url.clone()], rest: Vec::new(), log_indexes: Vec::new(), log_indexes_seeded: Vec::new(), nodes_seeded: Vec::new() });
    assert_eq!(app::action::apply(&mut shell, app::action::Action::ReadChains), app::action::Applied::Started(app::task::Kind::ChainReads));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !shell.drain().iter().any(|o| o.kind == app::task::Kind::ChainReads && !o.part) {
        assert!(std::time::Instant::now() < until, "the readings landed");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let words: Vec<(u64, Vec<bool>)> = shell.chain_reads.iter().map(|(c, v)| (*c, v.iter().map(|(_, x)| matches!(x, zikaron_send::fingerprint::Checked::Down(_))).collect())).collect();
    assert_eq!(words, vec![(WATCHED, vec![true, true, true]), (FAST, vec![false, false, false])], "the chain not answering is down on all three, the one answering is read on all three");
}

#[test]
fn a_table_that_refuses_whole_names_each_of_its_nodes_once() {
    let refusing = || {
        node(|m, b| match m {
            "eth_getLogs" => Reply::Error("{\"code\":-32000,\"message\":\"logs unavailable\"}".into()),
            _ => on_chain(FAST, m, b),
        })
    };
    let (one, two) = (refusing(), refusing());
    let eps = vec![app::chainx::Endpoint::at(FAST, one.url.clone()), app::chainx::Endpoint::at(FAST, two.url.clone())];
    let mut g = ground();
    g.earlier.clear();
    let u = app::widex::scan_landing_said(Some((&eps, &g)), &[], &g.senders, app::widex::Ask::First, &zikaron_anchor::scan::Pick::All, &mut |_| {}).err().expect("every node of the table refused");
    for n in [&one, &two] {
        let at = zikaron_net::sayable(&n.url);
        assert_eq!(u.unanswered.iter().filter(|l| l.starts_with(at.as_str())).count(), 1, "{at} is named once, by its own line: {:?}", u.unanswered);
    }
    assert_eq!(u.unanswered.len(), 2, "one line for each node, none for the table as a whole: {:?}", u.unanswered);
}
