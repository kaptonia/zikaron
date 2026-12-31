use super::send_gates::{bench, chain, first_param, hash_of, homes, node, nothing_broadcast, send, tidy, Node, Reply, PLENTY};
use app::action::{apply, Action, Applied};
use app::fault::Known;
use app::queue::{Kept as _, Step};
use app::task::Done;

fn disk(form: &str) -> app::queue::Queue {
    app::queue::Queue::read(&app::home::Home::bare(homes().join(form).join("home"))).expect("the queue reads")
}

fn log_of(registry: [u8; 20], from: [u8; 20], hash: &str, tx: u8) -> String {
    format!(
        "{{\"address\":\"{}\",\"blockNumber\":\"0x9\",\"data\":\"0x\",\"logIndex\":\"0x0\",\"topics\":[\"{}\",\"0x{}{}\",\"{}\"],\"transactionHash\":\"0x{}\"}}",
        zikaron::hexfmt::encode(&registry),
        zikaron::hexfmt::encode(&zikaron_anchor::scan::topic0()),
        "00".repeat(12),
        zikaron::hexfmt::encode(&from).trim_start_matches("0x"),
        hash,
        format!("{tx:02x}").repeat(32)
    )
}

fn batch_of(shell: &app::shell::Shell) -> (String, [u8; 20]) {
    (shell.next_batch_here(1).first().cloned().expect("a queued entry"), shell.anchor.expect("an anchor key").0)
}

#[test]
fn what_the_chain_holds_from_this_key_is_refused_before_anything_is_signed() {
    if super::alone_in(module_path!(), "what_the_chain_holds_from_this_key_is_refused_before_anything_is_signed") {
        return;
    }
    let mut kept = Vec::new();
    for form in ["heldHere", "otherSender", "otherContract", "logsRefused", "oneRefusedOneHeld", "oneRefusedOneEmpty"] {
        let said: std::sync::Arc<std::sync::Mutex<Option<(String, [u8; 20])>>> = std::sync::Arc::new(std::sync::Mutex::new(None));
        let holding = |said: std::sync::Arc<std::sync::Mutex<Option<(String, [u8; 20])>>>, registry: Option<[u8; 20]>, sender: Option<[u8; 20]>| {
            node(move |m, b| match m {
                "eth_getLogs" => {
                    let Some((hash, from)) = said.lock().expect("said").clone() else { return Reply::Result("[]".into()) };
                    Reply::Result(format!("[{}]", log_of(registry.unwrap_or([0x11; 20]), sender.unwrap_or(from), &hash, 0x9a)))
                }
                _ => chain(m, b, PLENTY),
            })
        };
        let refusing = || {
            node(|m, b| match m {
                "eth_getLogs" => Reply::Error("{\"code\":-32000,\"message\":\"logs unavailable\"}".into()),
                _ => chain(m, b, PLENTY),
            })
        };
        let nodes: Vec<Node> = match form {
            "heldHere" => vec![holding(said.clone(), None, None)],
            "otherSender" => vec![holding(said.clone(), None, Some([0x22; 20]))],
            "otherContract" => vec![holding(said.clone(), Some([0x33; 20]), None)],
            "logsRefused" => vec![refusing()],
            "oneRefusedOneHeld" => vec![refusing(), holding(said.clone(), None, None)],
            "oneRefusedOneEmpty" => vec![refusing(), node(|m, b| chain(m, b, PLENTY))],
            other => panic!("no form {other}"),
        };
        let refs: Vec<&Node> = nodes.iter().collect();
        let mut shell = bench(form, &refs);
        let (id, from) = batch_of(&shell);
        *said.lock().expect("said") = Some((id.clone(), from));
        let got = send(&mut shell);
        kept.push(shell);
        match form {
            "heldHere" | "oneRefusedOneHeld" => {
                let f = got.expect_err("held already: refused");
                assert_eq!(f.which(), Some(Known::OnChain), "{form}: {f:?}");
                assert!(f.tail().contains(&id), "{form}: the hash held is named: {}", f.tail());
                nothing_broadcast(form, &refs);
                assert_eq!(disk(form).step_of(&id), Some(&Step::Refused { said: Known::OnChain.as_str().into() }), "{form}: recorded refused with the code");
            }
            "logsRefused" => {
                let f = got.expect_err("no answer: refused");
                assert_eq!(f.which(), Some(Known::Unreachable), "{form}: {f:?}");
                assert_eq!((f.what_key(), f.then_key()), (Some(app::lang::Key::FaultWhatUnanswered), Some(app::lang::Key::FaultNextUnanswered)), "{form}: {f:?}");
                nothing_broadcast(form, &refs);
            }
            _ => assert!(matches!(got, Ok(Done::Submitted { .. })), "{form}: not this key's anchor here, sent: {got:?}"),
        }
    }
    tidy();
}

#[test]
fn a_batch_is_landed_in_flight_before_its_bytes_go() {
    if super::alone_in(module_path!(), "a_batch_is_landed_in_flight_before_its_bytes_go") {
        return;
    }
    let mut kept = Vec::new();
    for form in ["taken", "refused", "closed"] {
        let at_cast: std::sync::Arc<std::sync::Mutex<Option<(String, app::queue::Queue)>>> = std::sync::Arc::new(std::sync::Mutex::new(None));
        let (seen, home) = (at_cast.clone(), homes().join(form).join("home"));
        let n = node(move |m, b| match m {
            "eth_sendRawTransaction" => {
                let q = app::queue::Queue::read(&app::home::Home::bare(home.clone())).expect("the queue reads at the broadcast");
                *seen.lock().expect("seen") = Some((hash_of(&first_param(b)), q));
                match form {
                    "refused" => Reply::Error("{\"code\":-32000,\"message\":\"insufficient funds for gas * price + value\"}".into()),
                    "closed" => Reply::Close,
                    _ => chain(m, b, PLENTY),
                }
            }
            _ => chain(m, b, PLENTY),
        });
        let mut shell = bench(form, &[&n]);
        let (id, _) = batch_of(&shell);
        let got = send(&mut shell);
        kept.push(shell);
        let (hash, then) = at_cast.lock().expect("seen").clone().expect("the bytes reached the node");
        match then.step_of(&id) {
            Some(Step::Submitted { tx, nonce, .. }) => assert_eq!((tx.as_str(), *nonce), (hash.as_str(), Some(5)), "{form}: landed with the hash and nonce signed"),
            other => panic!("{form}: not landed as submitted when the bytes went: {other:?}"),
        }
        let now = disk(form);
        match form {
            "taken" => {
                assert!(matches!(got, Ok(Done::Submitted { ref tx, .. }) if *tx == hash), "{form}: {got:?}");
                assert_eq!(now.step_of(&id).and_then(Step::awaited).map(|(t, _)| t), Some(vec![hash.clone()]), "{form}: in flight");
            }
            "refused" => {
                let f = got.expect_err("refused");
                assert_eq!(f.which(), Some(Known::InsufficientFunds), "{form}");
                assert_eq!(now.step_of(&id), Some(&Step::Refused { said: Known::InsufficientFunds.as_str().into() }), "{form}: back, refused with the code");
                assert_eq!(f.out(), None, "{form}: nothing out");
                assert!(matches!(app::door::refused(&f), zikaron_glue::door::Reply::Refused { .. }), "{form}: the door answers a refusal");
            }
            _ => {
                let f = got.expect_err("unknown: refused");
                assert_eq!(f.which(), Some(Known::Unreachable), "{form}");
                assert_eq!(now.step_of(&id).and_then(Step::awaited).map(|(t, _)| t), Some(vec![hash.clone()]), "{form}: left in flight");
                assert_eq!(f.out(), Some(hash.as_str()), "{form}: the transaction out");
                assert!(matches!(app::door::refused(&f), zikaron_glue::door::Reply::Unheard { ref tx, .. } if *tx == hash), "{form}: the door answers it unheard");
            }
        }
    }
    #[cfg(unix)]
    {
        let form = "unwritable";
        let n = node(|m, b| chain(m, b, PLENTY));
        let mut shell = bench(form, &[&n]);
        let (id, _) = batch_of(&shell);
        let room = app::home::Home::bare(homes().join(form).join("home")).dir(app::home::Slot::Settings);
        let mut p = std::fs::metadata(&room).expect("the room").permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&room, p.clone()).expect("the room made read-only");
        let got = send(&mut shell);
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        std::fs::set_permissions(&room, p).expect("the room given back");
        let f = got.expect_err("not landed: not sent");
        assert!(f.which() != Some(Known::OnChain) && f.which() != Some(Known::InsufficientFunds), "{form}: the write's own refusal: {f:?}");
        assert!(n.raws().is_empty(), "{form}: nothing broadcast");
        assert_eq!(disk(form).step_of(&id), Some(&Step::Queued), "{form}: the queue as it was");
        kept.push(shell);
    }
    tidy();
}

#[test]
fn a_batch_this_home_has_out_is_asked_about_by_hash_and_not_signed_again() {
    if super::alone_in(module_path!(), "a_batch_this_home_has_out_is_asked_about_by_hash_and_not_signed_again") {
        return;
    }
    let form = "earlier";
    let n = node(|m, b| chain(m, b, PLENTY));
    let mut shell = bench(form, &[&n]);
    let (id, _) = batch_of(&shell);
    let out = format!("0x{}", "5e".repeat(32));
    let home = app::home::Home::bare(homes().join(form).join("home"));
    let (marked, _) = app::queue::amend(&home, |q| q.mark(std::slice::from_ref(&id), Step::Submitted { tx: out.clone(), chain: 31337, nonce: Some(4) })).expect("written behind the window");
    assert_eq!(marked, 1);
    assert_eq!(shell.queue.step_of(&id), Some(&Step::Queued), "the window's copy does not know yet");
    let got = send(&mut shell);
    assert!(matches!(got, Ok(Done::Submitted { ref tx, ref ids, .. }) if *tx == out && *ids == vec![id.clone()]), "{form}: that batch, by its hash: {got:?}");
    nothing_broadcast(form, &[&n]);
    drop(shell);
    tidy();
}

#[test]
fn a_queue_changed_before_the_first_look_is_read_at_it() {
    if super::alone_in(module_path!(), "a_queue_changed_before_the_first_look_is_read_at_it") {
        return;
    }
    let form = "firstlook";
    let n = node(|m, b| chain(m, b, PLENTY));
    let mut shell = bench(form, &[&n]);
    let (id, _) = batch_of(&shell);
    let root = homes().join(form).join("home");
    let home = app::home::Home::bare(root.clone());
    assert!(matches!(app::action::apply_settled(&mut shell, Action::SetCliAlone { lasts: app::machine::Lasts::Never, pin: "27618394".into() }), Applied::CliAloneSet(_)));
    let held = zikaron_seal::writer::take(&root, &app::home::machine_dir().expect("machine")).expect("the command line's turn");
    assert!(matches!(held.took, zikaron_seal::writer::Took::Writer), "the command line holds the lock");
    let _ = apply(&mut shell, Action::OpenHome { root: root.display().to_string() });
    let sub = Step::Submitted { tx: format!("0x{}", "7a".repeat(32)), chain: 31337, nonce: Some(0) };
    app::queue::amend(&home, |q| q.mark(std::slice::from_ref(&id), sub.clone())).expect("written behind the window");
    assert_eq!(shell.queue.step_of(&id), Some(&Step::Queued), "not looked yet");
    let at = if shell.followed_at.is_finite() { shell.followed_at.max(0.0) } else { 0.0 } + 100.0;
    super::look_landed(&mut shell, at);
    assert_eq!(shell.queue.step_of(&id), Some(&sub), "the first look reads what changed since the opening");
    drop(held);
    drop(shell);
    tidy();
}

#[test]
fn the_desktop_reads_the_queue_file_again_when_only_it_changed() {
    if super::alone_in(module_path!(), "the_desktop_reads_the_queue_file_again_when_only_it_changed") {
        return;
    }
    let form = "follows";
    let n = node(|m, b| chain(m, b, PLENTY));
    let mut shell = bench(form, &[&n]);
    let (id, _) = batch_of(&shell);
    let base = if shell.followed_at.is_finite() { shell.followed_at.max(0.0) } else { 0.0 } + 100.0;
    let every = app::shell::FOLLOW_EVERY;
    super::look_landed(&mut shell, base);
    let seen = shell.seen_entries;
    let home = app::home::Home::bare(homes().join(form).join("home"));
    let sub = Step::Submitted { tx: format!("0x{}", "6f".repeat(32)), chain: 31337, nonce: Some(0) };
    app::queue::amend(&home, |q| q.mark(std::slice::from_ref(&id), sub.clone())).expect("written behind the window");
    assert_eq!(shell.queue.step_of(&id), Some(&Step::Queued), "not looked yet");
    super::look_landed(&mut shell, base + every + 1.0);
    assert_eq!(shell.seen_entries, seen, "no entry was added");
    assert_eq!(shell.queue.step_of(&id), Some(&sub), "the queue file alone changed: read again");
    let before = shell.queue.clone();
    super::look_landed(&mut shell, base + 2.0 * (every + 1.0));
    assert_eq!(shell.queue, before, "nothing changed: as it was");
    std::fs::remove_file(home.dir(app::home::Slot::Settings).join(app::queue::FILE)).expect("the file removed");
    super::look_landed(&mut shell, base + 3.0 * (every + 1.0));
    assert!(shell.queue.items.is_empty(), "no file: an empty queue: {:?}", shell.queue);
    drop(shell);
    tidy();
}

#[test]
fn the_senders_codes_are_spelled_as_the_desktop_spells_them() {
    for c in zikaron_send::Code::ALL {
        assert_eq!(app::fault::known_of_sent(c).as_str(), c.as_str(), "{c:?}");
    }
}

#[test]
fn a_receipt_settles_under_the_lock_it_finds_or_takes() {
    super::vault_open();
    use zikaron_seal::writer::{take, Took};
    let dir = std::env::temp_dir().join(format!("zk-test-settle-lock-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let home = app::home::Home::open_or_create(&dir).expect("home");
    let machine = app::home::machine_dir().expect("machine");
    let busy = || matches!(take(home.root(), &machine).map(|t| t.took), Ok(Took::Busy { .. }));
    let mut lock = app::lock::take(&home).expect("lock");
    let hand = lock.hand();
    assert_eq!(app::lock::settling(Some(&hand), home.root(), busy).ok(), Some(true), "under the shell's lock");
    assert!(lock.held(), "the shell keeps it");
    lock.release();
    assert_eq!(app::lock::settling(Some(&hand), home.root(), busy).ok(), Some(true), "taken for the one write");
    assert!(!lock.held() && !busy(), "and let go after");
    drop(lock);
    assert_eq!(app::lock::settling(Some(&hand), home.root(), busy).ok(), Some(true), "the shell's lock gone: taken the same way");
    assert!(!busy());
    let again = app::lock::take(&home).expect("the lock taken again");
    let started = std::time::Instant::now();
    assert_eq!(app::lock::settling(Some(&hand), home.root(), busy).ok(), Some(true), "under the lock taken again");
    assert!(started.elapsed() < app::lock::SETTLE_STEP * 5, "at once, not after asking again and again");
    assert!(again.held(), "the shell keeps it");
    drop(again);
    std::fs::write(zikaron_seal::writer::mark_path(home.root()), format!("{}\n", "ab".repeat(16))).expect("another machine's mark");
    let other = app::lock::take(&home).expect("the lock as another machine's home");
    assert_eq!(other.mode(), app::lock::Mode::OtherMachine);
    let mut ran = false;
    let got = app::lock::settling(Some(&other.hand()), home.root(), || ran = true);
    assert!(matches!(&got, Err(f) if f.which() == Some(app::fault::Known::ReadOnly)) && !ran, "not settled under another machine's home: {got:?}");
    drop(other);
    let go = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let wait = |go: std::sync::Arc<std::sync::atomic::AtomicBool>| {
        move || {
            while !go.load(std::sync::atomic::Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            Err(app::fault::Fault::unknown("done".to_string()))
        }
    };
    let mut tasks = app::task::Tasks::new();
    assert_eq!(tasks.spawn_turnless(app::task::Kind::Anchor, wait(go.clone())), app::task::Spawned::Started);
    assert!(!tasks.holds_turn(), "a receipt wait holds no turn");
    assert_eq!(tasks.spawn(app::task::Kind::Record, wait(go.clone())), app::task::Spawned::Started);
    assert!(tasks.holds_turn(), "a record does");
    go.store(true, std::sync::atomic::Ordering::SeqCst);
    let bound = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !tasks.flying().is_empty() && std::time::Instant::now() < bound {
        let _ = tasks.drain();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(tasks.flying().is_empty() && !tasks.holds_turn());
    let _ = std::fs::remove_dir_all(&dir);
}

fn send_all(shell: &mut app::shell::Shell, count: usize) -> Result<Done, app::fault::Fault> {
    match app::action::apply_settled(shell, Action::EstimateGas { count }) {
        Applied::Gas { .. } => {}
        other => panic!("not estimated: {other:?}"),
    }
    assert_eq!(apply(shell, Action::SendBatch { count }), Applied::Started(app::task::Kind::Anchor));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        if let Some(o) = shell.drain().into_iter().find(|o| o.kind == app::task::Kind::Anchor) {
            return o.result;
        }
        assert!(std::time::Instant::now() < until, "the send pass never landed");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

fn holding(ids: std::sync::Arc<std::sync::Mutex<(Vec<String>, [u8; 20])>>, takes: bool) -> Node {
    node(move |m, b| match m {
        "eth_getLogs" => {
            let (ids, from) = ids.lock().expect("ids").clone();
            Reply::Result(format!("[{}]", ids.iter().map(|id| log_of([0x11; 20], from, id, 0x9a)).collect::<Vec<_>>().join(",")))
        }
        "eth_sendRawTransaction" if !takes => Reply::Error("{\"code\":-32000,\"message\":\"insufficient funds for gas * price + value\"}".into()),
        _ => chain(m, b, PLENTY),
    })
}

#[test]
fn one_entry_already_on_chain_does_not_hold_back_the_others_of_its_batch() {
    if super::alone_in(module_path!(), "one_entry_already_on_chain_does_not_hold_back_the_others_of_its_batch") {
        return;
    }
    let bare = |id: &str| id.trim_start_matches("0x").to_ascii_lowercase();
    for form in ["agreed", "thenRefused", "oneNodeSays", "allOnChain"] {
        let none = || std::sync::Arc::new(std::sync::Mutex::new((Vec::new(), [0u8; 20])));
        let (at_a, at_b) = (none(), none());
        let (a, b) = (holding(at_a.clone(), form != "thenRefused"), holding(at_b.clone(), form != "thenRefused"));
        let mut shell = bench(form, &[&a, &b]);
        let ids = shell.next_batch_here(usize::MAX);
        assert!(ids.len() >= 2, "{form}: more than one waits: {ids:?}");
        let from = shell.anchor.expect("an anchor key").0;
        let on = if form == "allOnChain" { ids.clone() } else { vec![ids[0].clone()] };
        *at_a.lock().expect("a") = (on.clone(), from);
        *at_b.lock().expect("b") = (if form == "oneNodeSays" { Vec::new() } else { on.clone() }, from);
        let got = send_all(&mut shell, ids.len());
        let raws = [a.raws(), b.raws()].concat();
        let q = disk(form);
        let marks: Vec<_> = ids.iter().map(|id| q.step_of(id).cloned()).collect();
        match form {
            "agreed" => {
                assert!(matches!(&got, Ok(Done::Submitted { held, .. }) if *held == ids[..1]), "victim: one with several entries waiting, one of them put on chain by another machine, for whom none of the others ever goes: {got:?}");
                assert!(ids[1..].iter().all(|id| raws[0].contains(&bare(id))) && !raws[0].contains(&bare(&ids[0])), "the rest, without it");
                assert!(!q.has(&ids[0]) && q.anchored_here(&ids[0]), "it left the queue as on chain: {marks:?}");
            }
            "thenRefused" => {
                let f = got.expect_err("refused");
                assert_eq!((f.which(), f.gone()), (Some(Known::InsufficientFunds), &ids[..1]));
                assert!(!q.has(&ids[0]), "it left all the same");
                assert!(ids[1..].iter().all(|id| q.step_of(id) == Some(&Step::Refused { said: Known::InsufficientFunds.as_str().into() })), "the others say why they did not go, and not that they are on chain: {marks:?}");
            }
            _ => {
                assert_eq!(got.expect_err("refused").which(), Some(Known::OnChain), "{form}");
                assert!(raws.is_empty() && q.has(&ids[0]), "{form}: nothing goes and nothing leaves: {marks:?}");
            }
        }
    }
    tidy();
}

#[test]
fn what_left_and_what_is_still_owed_go_with_the_answer_on_every_road() {
    use zikaron_cli::sealedsend::left_and_owed;
    let id = |b: u8| format!("0x{}", format!("{b:02x}").repeat(32));
    let mut q = app::queue::Queue { chain: 31337, ..Default::default() };
    for b in [2, 3] {
        q.push(&id(b), 1);
    }
    let both = vec![id(2), id(3)];
    assert_eq!(left_and_owed(vec![id(1)], None), (vec![id(1)], Vec::new()), "the rest went: what left is named");
    assert_eq!(left_and_owed(vec![id(1)], Some((None, &q))), (vec![id(1)], both.clone()), "victim: a script told only why the rest did not go, and not that they are still owed");
    assert_eq!(left_and_owed(Vec::new(), Some((Some(&[]), &q))), (Vec::new(), both), "said by one node alone: nothing left, all still to send");
    assert_eq!(left_and_owed(Vec::new(), Some((None, &q))), (Vec::new(), Vec::new()), "a refusal of another kind with nothing cleared is answered as before");
    assert_eq!(left_and_owed(Vec::new(), Some((Some(&[id(2), id(3)]), &q))), (Vec::new(), Vec::new()), "all of them there: as before");
}

#[test]
fn a_succession_that_leaves_one_chain_after_another_is_named_once() {
    use zikaron_cli::sealedsend::{leaving, left_and_owed};
    let id = |b: u8| format!("0x{}", format!("{b:02x}").repeat(32));
    let mut q = app::queue::Queue { chain: 1, ..Default::default() };
    for (b, alone) in [(1, true), (2, true), (3, false)] {
        let _ = q.push_entry(&id(b), alone, &[10], 1);
    }
    let all = q.clone();
    let place = |x: &str| (1..=3u8).find(|b| id(*b) == x).map(|b| zikaron_seal::queue::Place { law: zikaron_glue::book::Law::One, seq: u64::from(b), alone: b < 3, carried_on: None });
    let (there, mut gone, mut turns) = (vec![id(1), id(2)], Vec::new(), 0);
    while let Some((chain, ids)) = q.next_batch(usize::MAX, place) {
        let on: Vec<String> = leaving(&q, &there, chain).into_iter().map(|(x, _)| x).filter(|x| ids.contains(x)).collect();
        if on.is_empty() {
            break;
        }
        q.seen_out_on(&on, chain);
        gone.extend(on);
        turns += 1;
    }
    assert_eq!((turns, gone.len()), (4, 4), "each leaves the queue of each chain in a turn of its own");
    assert_eq!(left_and_owed(gone, None), (there, Vec::new()), "victim: one who counts four gone where two were");
    assert_eq!(left_and_owed(Vec::new(), Some((Some(&[]), &all))).1, vec![id(1), id(2), id(3)], "victim: one who counts what is still owed by it");
}
