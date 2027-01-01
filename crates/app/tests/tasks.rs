use app::fault::{Fault, Known};
use app::task::{Done, Kind, Outcome, Tasks};

fn land(t: &mut Tasks, k: Kind) {
    for _ in 0..2000 {
        if t.drain_at(1.0).iter().any(|o| o.kind == k) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    panic!("the task never landed");
}

#[test]
fn a_press_is_answered_by_a_later_landing_only() {
    let mut t = Tasks::new();
    let _ = t.spawn(Kind::Chain, || Err(Fault::known(Known::Unreachable, String::new())));
    land(&mut t, Kind::Chain);
    let stamp = t.landings(Kind::Chain);
    assert!(!t.answered_since(Kind::Chain, stamp), "the answer already there is not the press's");
    let go = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let held = go.clone();
    let _ = t.spawn(Kind::Chain, move || {
        while !held.load(std::sync::atomic::Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        Err(Fault::known(Known::Unreachable, String::new()))
    });
    assert!(!t.answered_since(Kind::Chain, stamp), "in flight is not answered");
    t.forget(Kind::Chain);
    assert!(!t.answered_since(Kind::Chain, stamp), "a cleared mark is not an answer");
    go.store(true, std::sync::atomic::Ordering::SeqCst);
    land(&mut t, Kind::Chain);
    assert!(t.answered_since(Kind::Chain, stamp), "the landing after the press answers it");
}

#[test]
fn every_task_kind_has_a_progress_slot() {
    for k in app::task::Kind::ALL {
        app::task::stage_at(k, 1);
        assert_eq!(app::task::stage(k).map(|s| s.at), Some(1), "{} has no progress slot", k.as_str());
    }
}

fn landed(tasks: &mut Tasks, kind: Kind, result: Result<Done, app::fault::Fault>) -> Outcome {
    assert_eq!(tasks.spawn(kind, move || result), app::task::Spawned::Started);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if let Some(o) = tasks.drain().into_iter().find(|o| o.kind == kind) {
            return o;
        }
        assert!(std::time::Instant::now() < until, "{kind:?} landed");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

fn balance() -> Done {
    Done::Chain { gas_wei: Some(1), sources: 1, single_source: true, unanswered: Vec::new(), differed: Vec::new(), head_time: None }
}

fn audited(recounted: bool) -> Done {
    Done::Audited {
        label: String::new(),
        complete: true,
        broken: false,
        entries: 1,
        report: zikaron::json::Value::Null,
        unanswered: Vec::new(),
        unproven: Vec::new(),
        asked: 1,
        single_source: true,
        fragment: zikaron::json::Value::Null,
        recounted,
    }
}

fn unreached() -> app::fault::Fault {
    app::fault::Fault::known(app::fault::Known::Unreachable, String::new())
}

#[test]
fn a_landing_that_moves_the_last_sync_rereads_the_gas_balance_and_the_balance_read_itself_does_not() {
    let mut tasks = Tasks::new();
    let read = landed(&mut tasks, Kind::Chain, Ok(balance()));
    assert!(app::landing::chain_answered(read.result.as_ref().unwrap()) && !app::landing::rereads_gas(&read, &tasks), "the balance read moves the last sync and reads nothing more");
    let later = landed(&mut tasks, Kind::Audit, Ok(audited(false)));
    assert!(app::landing::chain_answered(later.result.as_ref().unwrap()) && app::landing::rereads_gas(&later, &tasks), "an answer from the chain after the balance was read rereads it");
    let failed = landed(&mut tasks, Kind::Audit, Err(unreached()));
    assert!(!app::landing::rereads_gas(&failed, &tasks), "no answer from the chain, the last sync stands and so does the balance");
    let verified = landed(&mut tasks, Kind::Verify, Err(unreached()));
    assert!(!app::landing::rereads_gas(&verified, &tasks), "a read that did not move the last sync leaves the balance alone");
    for kind in app::landing::TABLE.iter().filter(|r| r.then == app::landing::Then::ReadChain).map(|r| r.kind) {
        let wrote = landed(&mut tasks, kind, Err(unreached()));
        assert!(app::landing::rereads_gas(&wrote, &tasks), "{kind:?} sends on this home's chain: the balance is read after it, answered or not");
    }
    assert_ne!(app::landing::of(Kind::Chain).then, app::landing::Then::ReadChain);
}

#[test]
fn a_balance_read_alongside_the_landing_is_not_read_twice() {
    let mut tasks = Tasks::new();
    let (go, wait) = std::sync::mpsc::channel::<()>();
    assert_eq!(tasks.spawn(Kind::Chain, move || {
        let _ = wait.recv();
        Ok(balance())
    }), app::task::Spawned::Started);
    let alongside = landed(&mut tasks, Kind::Audit, Ok(audited(false)));
    assert!(!app::landing::rereads_gas(&alongside, &tasks), "the balance is still being read: no second read");
    let _ = go.send(());
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while tasks.in_flight(Kind::Chain) {
        let _ = tasks.drain();
        assert!(std::time::Instant::now() < until, "the balance read landed");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert!(!app::landing::rereads_gas(&alongside, &tasks), "the balance read with it has landed: no second read");
    let after = landed(&mut tasks, Kind::Chain, Ok(balance()));
    let audit = landed(&mut tasks, Kind::Audit, Ok(audited(false)));
    assert!(app::landing::rereads_gas(&audit, &tasks) && !app::landing::rereads_gas(&after, &tasks), "a balance read that landed before the answer was asked does not cover it");
}

#[test]
fn an_audit_worked_out_again_here_without_the_chain_moves_neither_the_last_sync_nor_the_balance() {
    let mut tasks = Tasks::new();
    let _ = landed(&mut tasks, Kind::Chain, Ok(balance()));
    let recounted = landed(&mut tasks, Kind::Audit, Ok(audited(true)));
    assert!(!app::landing::chain_answered(recounted.result.as_ref().unwrap()) && !app::landing::rereads_gas(&recounted, &tasks), "worked out here with no question to the chain: the last sync and the balance stand");
    let asked = landed(&mut tasks, Kind::Audit, Ok(audited(false)));
    assert!(app::landing::chain_answered(asked.result.as_ref().unwrap()) && app::landing::rereads_gas(&asked, &tasks), "an audit that asked the chain moves the last sync and reads the balance again");
}

#[derive(Clone, Default)]
struct Slow(std::sync::Arc<std::sync::atomic::AtomicUsize>);

impl zikaron_anchor::rpc::Endpoint for Slow {
    fn call(&mut self, _: &str, _: &zikaron::json::Value) -> Result<zikaron_anchor::wire::W, zikaron_anchor::rpc::Trouble> {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(5));
        Ok(zikaron_anchor::wire::parse(b"\"0x1\"").expect("json"))
    }
    fn asks_a_node(&self) -> bool {
        true
    }
    fn name(&self) -> String {
        "slow".into()
    }
    fn place(&self) -> String {
        "slow".into()
    }
}

fn asking(t: &mut Tasks, kind: Kind) -> (std::sync::Arc<std::sync::atomic::AtomicUsize>, std::sync::mpsc::Receiver<usize>) {
    let ep = Slow::default();
    let (asked, (done, ends)) = (ep.0.clone(), std::sync::mpsc::channel());
    let _ = t.spawn(kind, move || {
        let action = zikaron_anchor::action::current().expect("the task's own");
        let mut ep = ep;
        let n = std::thread::spawn(move || {
            let _in = zikaron_anchor::action::enter(action);
            (0..100).take_while(|_| zikaron_anchor::patience::ask(&mut ep, "eth_blockNumber", &zikaron::json::Value::Null).is_ok()).count()
        });
        let _ = done.send(n.join().expect("asked"));
        Err(Fault::known(Known::Unreachable, String::new()))
    });
    while asked.load(std::sync::atomic::Ordering::SeqCst) < 3 {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    (asked, ends)
}

#[test]
fn a_reading_nobody_waits_for_any_more_stops_asking_the_nodes() {
    let wait = std::time::Duration::from_secs(30);
    let mut t = Tasks::new();
    let (_, ends) = asking(&mut t, Kind::Audit);
    t.nodes_moved();
    assert!(ends.recv_timeout(wait).expect("it ended") < 100, "the nodes changed; victim: one who changed them three times, with three old readings still asking");
    let (asked, ends) = asking(&mut t, Kind::Review);
    t.nodes_moved();
    let (before, until) = (asked.load(std::sync::atomic::Ordering::SeqCst), std::time::Instant::now() + wait);
    while asked.load(std::sync::atomic::Ordering::SeqCst) < before + 5 && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    t.new_epoch();
    let n = ends.recv_timeout(wait).expect("it ended");
    assert!(n > 5 && n < 100, "a reading the nodes' change does not drop goes on until the home is left: {n}");
    let (_, ends) = asking(&mut t, Kind::Kit);
    t.nodes_moved();
    t.new_epoch();
    assert_eq!(ends.recv_timeout(wait).expect("it ended"), 100, "a task whose answer still lands asks to its end");
}

#[derive(Clone, Default)]
struct Batching(std::sync::Arc<std::sync::atomic::AtomicUsize>);

impl zikaron_anchor::rpc::Endpoint for Batching {
    fn call(&mut self, _: &str, _: &zikaron::json::Value) -> Result<zikaron_anchor::wire::W, zikaron_anchor::rpc::Trouble> {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(zikaron_anchor::wire::parse(b"\"0x1\"").expect("json"))
    }
    fn call_batch(&mut self, asks: &[zikaron_anchor::rpc::Ask<'_>]) -> Option<Result<zikaron_anchor::rpc::Batched, zikaron_anchor::rpc::Trouble>> {
        std::thread::sleep(std::time::Duration::from_millis(5));
        Some(Ok(asks.iter().map(|(m, p)| Some(self.call(m, p))).collect()))
    }
    fn name(&self) -> String {
        "batching".into()
    }
    fn place(&self) -> String {
        "batching".into()
    }
}

#[test]
fn a_reading_nobody_waits_for_any_more_sends_no_batch_either_and_lands_as_cut_short() {
    for (kind, lock) in [(Kind::Audit, false), (Kind::Review, true), (Kind::Kit, true)] {
        let mut t = Tasks::new();
        let node = Batching::default();
        let (asked, (done, ends)) = (node.0.clone(), std::sync::mpsc::channel());
        let _ = t.spawn(kind, move || {
            let mut ep = zikaron_anchor::endpoints::remembering("batching", Box::new(node));
            let two = |n: usize| [2 * n, 2 * n + 1].map(|i| ("eth_getTransactionReceipt", zikaron::json::Value::Arr(vec![zikaron::json::Value::Str(format!("0x{i:x}"))])));
            let n = (0..100).take_while(|n| matches!(ep.call_batch(&two(*n)), Some(Ok(_)))).count();
            let _ = done.send(n);
            Err(Fault::known(Known::Unreachable, String::new()))
        });
        while asked.load(std::sync::atomic::Ordering::SeqCst) < 6 {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        if lock { t.new_epoch() } else { t.nodes_moved() }
        let n = ends.recv_timeout(std::time::Duration::from_secs(30)).expect("it ended");
        let o = loop {
            if let Some(o) = t.drain().into_iter().next() {
                break o;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        };
        match kind {
            Kind::Kit => assert!(n == 100 && !o.cut_short, "a task whose answer still lands asks to its end: {n}"),
            _ => assert!(n < 100 && o.stale && o.cut_short, "{kind:?}: victim: one who changed the nodes and whose old node is still asked every receipt: {n}"),
        }
    }
}

#[test]
fn a_look_that_found_nothing_moved_wakes_no_window_and_every_other_landing_does() {
    let root = std::env::temp_dir().join(format!("zk-still-look-{}", std::process::id()));
    std::fs::create_dir_all(&root).expect("a folder");
    let blank = app::shell::Base { r#gen: 0, entries: None, queue: None, pens: None, rooted: false };
    let first = app::shell::look(&root, blank);
    let base = app::shell::Base { entries: Some(first.now.entries), queue: Some(first.now.queue), pens: first.pens, ..blank };
    let mut t = Tasks::new();
    let woken = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let rung = woken.clone();
    t.wake_with(Some(std::sync::Arc::new(move || {
        rung.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    })));
    let rung = || woken.load(std::sync::atomic::Ordering::SeqCst);
    let (at, seen) = (root.clone(), base);
    let _ = t.spawn(Kind::Look, move || Ok(Done::Looked(Box::new(app::shell::look(&at, seen)))));
    land(&mut t, Kind::Look);
    std::thread::sleep(std::time::Duration::from_millis(30));
    assert_eq!(rung(), 0, "nothing moved on disk: no frame for it");
    let at = root.clone();
    let _ = t.spawn(Kind::Look, move || Ok(Done::Looked(Box::new(app::shell::look(&at, app::shell::Base { entries: Some(9), ..base })))));
    land(&mut t, Kind::Look);
    let _ = t.spawn(Kind::Chain, || Err(Fault::known(Known::Unreachable, String::new())));
    land(&mut t, Kind::Chain);
    std::thread::sleep(std::time::Duration::from_millis(30));
    assert_eq!(rung(), 2, "what moved, and a landing of any other kind, wake the window");
    assert!(!t.polled(), "a window that is woken does not poll");
    let _ = std::fs::remove_dir_all(&root);
}
