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
