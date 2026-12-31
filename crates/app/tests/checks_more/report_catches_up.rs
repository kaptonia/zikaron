use super::send_gates::{bench, chain, node, tidy, PLENTY};
use app::action::{apply, Action, Applied};
use app::fault::{Fault, Known};
use app::task::{Done, Kind};
use std::time::{Duration, Instant};
use zikaron::json::Value;

fn audit_lands(shell: &mut app::shell::Shell, result: Result<Done, Fault>, now: f64) {
    let _ = shell.tasks.spawn(Kind::Audit, move || result);
    let until = Instant::now() + Duration::from_secs(60);
    while !shell.drain_at(now).iter().any(|o| o.kind == Kind::Audit) {
        assert!(Instant::now() < until, "the audit landed");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn report(unanchored: &[String], complete: bool) -> Done {
    let rows = |ids: &[String]| Value::Arr(ids.iter().map(|i| Value::Str(i.clone())).collect());
    let report = Value::Obj(vec![
        ("anchored".into(), Value::Arr(Vec::new())),
        ("missing".into(), Value::Arr(Vec::new())),
        (zikaron::v2::tokens::Key::Unanchored.as_str().into(), rows(unanchored)),
    ]);
    let label = if complete { zikaron::v2::tokens::Label::Complete } else { zikaron::v2::tokens::Label::Gaps }.as_str().to_string();
    Done::Audited { label, complete, broken: false, entries: 2, report, unanswered: Vec::new(), unproven: Vec::new(), asked: 1, single_source: false, fragment: Value::Null, recounted: false }
}

#[test]
fn a_report_behind_the_receipts_is_asked_again_a_pause_after_each_try() {
    if super::alone_in(module_path!(), "a_report_behind_the_receipts_is_asked_again_a_pause_after_each_try") {
        return;
    }
    let n = node(|m, b| chain(m, b, PLENTY));
    let mut shell = bench("report-asked-again", &[&n]);
    let id = shell.next_batch_here(1).first().cloned().expect("a queued entry");
    let pause = app::shell::AUDIT_LAG_AGAIN;
    audit_lands(&mut shell, Ok(report(std::slice::from_ref(&id), true)), 10.0);
    assert_eq!(shell.audit_lag_at(), None, "no receipt for it yet: nothing to ask again");
    shell.queue.blocks.push(app::queue::Block { id: id.clone(), tx: format!("0x{}", "ab".repeat(32)), chain: 31337, block: 0x30 });
    assert_eq!(shell.audit_lag_at(), Some(10.0 + pause), "a pause after the report landed");
    assert!(!shell.audit_lags(11.0) && shell.audit_lags(10.0 + pause));
    audit_lands(&mut shell, Err(Fault::known(Known::Unreachable, "node".to_string())), 10.0 + pause);
    assert!(shell.audit.is_some(), "the report in hand stays");
    assert_eq!(shell.audit_lag_at(), Some(10.0 + 2.0 * pause), "timed from the try");
    assert!(!shell.audit_lags(10.0 + pause + 0.5), "not at the frame the failure brings");
    assert!(shell.audit_lags(10.0 + 2.0 * pause), "asked again a pause later");
    audit_lands(&mut shell, Ok(report(&[], true)), 50.0);
    assert_eq!(shell.audit_lag_at(), None);
    tidy();
}

#[test]
fn every_change_of_the_node_table_reads_the_chain_again() {
    if super::alone_in(module_path!(), "every_change_of_the_node_table_reads_the_chain_again") {
        return;
    }
    let n = node(|m, b| chain(m, b, PLENTY));
    let mut shell = bench("table-change-read-again", &[&n]);
    shell.commit_settings(|s| {
        if let Some(c) = s.chain_mut(31337) {
            c.nodes = vec![n.url.clone()];
            c.rest = vec!["https://127.0.0.1:9/api".into()];
        }
    })
    .expect("saved");
    for on in [true, false] {
        assert!(matches!(apply(&mut shell, Action::SetRestMode { on }), Applied::RestMode(x) if x == on), "switched");
        assert!(shell.chain.is_none(), "the reading over the table before is gone");
        assert!(shell.tasks.in_flight(Kind::Chain), "read again at once (REST rows {on})");
        let until = Instant::now() + Duration::from_secs(60);
        while !shell.drain().iter().any(|o| o.kind == Kind::Chain) {
            assert!(Instant::now() < until, "the reading landed");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(!matches!(shell.chain_reading(), Ok(None)), "read over the table as it stands: {:?}", shell.chain_reading());
    }
    let _ = apply(&mut shell, Action::SetRestMode { on: true });
    assert!(shell.endpoints.iter().any(|e| e.chain == 31337 && e.url.kind() == zikaron_send::node::Kind::Rest), "the row serves the basis chain");
    tidy();
}

#[test]
fn the_wizard_opens_by_itself_only_for_a_step_that_cannot_wait() {
    use app::nav::Progress;
    use app::roles::Role;
    let all = Progress { key: true, pin: true, own: app::own::OwnProgress { network: true, gas: true, genesis: true }, backup: true };
    for role in [Role::Author, Role::Grantee] {
        assert!(!all.wants_wizard(role), "everything done");
        assert!(Progress { pin: false, ..all }.wants_wizard(role), "no passcode: {role:?}");
        assert!(Progress { key: false, ..all }.wants_wizard(role), "no identity: {role:?}");
        assert!(!Progress { own: app::own::OwnProgress { genesis: false, gas: false, ..all.own }, backup: false, ..all }.wants_wizard(role), "only steps that can wait: {role:?}");
        assert!(!Progress { own: app::own::OwnProgress { network: false, ..all.own }, ..all }.wants_wizard(role), "the network as before: no opening by itself: {role:?}");
    }
}

#[test]
fn every_sheet_the_window_draws_is_counted_as_up() {
    let ctx = zikaron_ui::egui::Context::default();
    super::vault_open();
    let shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    let (_, each) = app::window::probe_each_sheet_is_one(shell);
    assert_eq!(each.len(), 5);
    for (name, up, back) in each {
        assert!(up, "{name} is a sheet up");
        assert!(!back, "the key change does not come back over {name}");
    }
}

#[test]
fn a_tail_check_that_writes_nothing_does_not_ask_the_audit_again() {
    if super::alone_in(module_path!(), "a_tail_check_that_writes_nothing_does_not_ask_the_audit_again") {
        return;
    }
    let n = node(|m, b| chain(m, b, PLENTY));
    let mut shell = bench("tail-check", &[&n]);
    let root = shell.home.as_ref().map(|h| h.root().to_path_buf()).expect("a home");
    let home = app::home::Home::bare(root.clone());
    let marked = app::restorex::State::NewerElsewhere { missing: 1, lacks: Vec::new() };
    audit_lands(&mut shell, Ok(report(&[], true)), 10.0);
    app::restorex::write(&home, &marked).expect("marked");
    shell.unfetched = Some(marked.clone());
    shell.audit_asked = Some(shell.book_mark);
    shell.tail_asked = Some(shell.book_mark);
    assert!(!shell.audit_stale(), "the report answers for this ledger");
    let elsewhere = app::restorex::Tail::NewerElsewhere { missing: 1, anchors: 3, lacks: vec!["ab".repeat(32)] };
    let at = root.clone();
    let _ = shell.tasks.spawn(Kind::Fetch, move || Ok(Done::TailChecked { checked: vec![(at, Ok(elsewhere), None)], unwritten: false }));
    let until = Instant::now() + Duration::from_secs(60);
    while !shell.drain_at(11.0).iter().any(|o| o.kind == Kind::Fetch) {
        assert!(Instant::now() < until, "the tail landed");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(matches!(shell.unfetched, Some(app::restorex::State::NewerElsewhere { missing: 1, .. })), "the mark stays: {:?}", shell.unfetched);
    assert!(!shell.audit_stale(), "a tail check that wrote nothing does not make the self-audit due again");
    assert!(!shell.tail_due(), "nor the tail, at this ledger");
    tidy();
}

#[test]
fn what_a_write_asks_is_what_is_said_and_a_send_asks_the_lock_too() {
    if super::alone_in(module_path!(), "what_a_write_asks_is_what_is_said_and_a_send_asks_the_lock_too") {
        return;
    }
    let n = node(|m, b| chain(m, b, PLENTY));
    let mut w = bench("write-gates", &[&n]);
    assert!(w.pen_here() && w.may_send_entries().is_ok());
    w.office_trouble = Some(Fault::known(Known::OfficeNotInWords, String::new()));
    assert!(!w.pen_here(), "the header asks the key in office as every write does");
    w.office_trouble = None;
    let to = format!("0x{}", "77".repeat(20));
    w.handed = Some(to.clone());
    assert!(w.may_send_entries().is_ok(), "a ledger handed over still sends its succession");
    assert!(matches!(w.may_write_entries(), Err(f) if f.which() == Some(Known::HandedOver)), "and takes no entry");
    assert!(w.may_save_settings().is_ok(), "settings answer to their own writer: a ledger handed over is read only as a ledger");
    let was = w.reconciled.clone();
    w.reconciled = Some((zikaron::v2::tokens::Label::BrokenChain.as_str().to_string(), Default::default(), Default::default()));
    assert!(w.broken() && !w.writable() && w.may_save_settings().is_ok(), "a broken ledger is read only as a ledger and its nodes can still be fixed");
    w.reconciled = was;
    let root = w.home.as_ref().map(|h| h.root().display().to_string()).expect("a home");
    let ctx = zikaron_ui::egui::Context::default();
    let mut r = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    assert!(matches!(apply(&mut r, Action::OpenHome { root }), Applied::Homed { mode: app::lock::Mode::Reader, .. }));
    r.handed = Some(to);
    assert!(matches!(r.may_send_entries(), Err(f) if f.which() == Some(Known::ReadOnly)), "the reader sends nothing beside the writer");
    drop(r);
    tidy();
}

#[test]
fn a_report_stale_only_for_a_write_here_is_worked_out_again_without_the_chain() {
    if super::alone_in(module_path!(), "a_report_stale_only_for_a_write_here_is_worked_out_again_without_the_chain") {
        return;
    }
    let n = node(|m, b| chain(m, b, PLENTY));
    let mut shell = bench("report-recounted", &[&n]);
    let lands = |shell: &mut app::shell::Shell, now: f64| {
        let until = Instant::now() + Duration::from_secs(60);
        while !shell.drain_at(now).iter().any(|o| o.kind == Kind::Audit) {
            assert!(Instant::now() < until, "the audit landed");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    assert_eq!(apply(&mut shell, Action::Audit), Applied::Started(Kind::Audit));
    lands(&mut shell, 10.0);
    let read = shell.audit.clone().expect("a report read from the chain");
    assert!(read.fragment.member("anchors").is_some(), "{:?}", read.fragment);
    let questions = |n: &super::send_gates::Node| ["eth_chainId", "eth_blockNumber", "eth_getLogs", "eth_getBlockByNumber"].iter().map(|m| n.asked(m).len()).sum::<usize>();
    let asked = questions(&n);
    shell.book_mark += 1;
    assert!(shell.audit_stale());
    assert!(app::action::recount_audit(&mut shell), "worked out again here");
    lands(&mut shell, 20.0);
    let again = shell.audit.clone().expect("the report");
    assert_eq!(questions(&n), asked, "the nodes asked nothing");
    assert_eq!((again.mark, again.at, again.label.clone()), (shell.book_mark, read.at, read.label.clone()), "this ledger's, the chain reading's time kept");
    assert!(!shell.audit_stale());
    shell.book_mark += 1;
    shell.endpoints.push(app::chainx::Endpoint::at(31337, "http://127.0.0.1:9"));
    assert!(!app::action::recount_audit(&mut shell), "another node table: the chain's to read");
    tidy();
}

#[test]
fn the_time_of_the_last_reconciliation_is_the_chain_readings_not_that_of_a_count_made_here() {
    if super::alone_in(module_path!(), "the_time_of_the_last_reconciliation_is_the_chain_readings_not_that_of_a_count_made_here") {
        return;
    }
    let n = node(|m, b| chain(m, b, PLENTY));
    let mut shell = bench("reconciled-at", &[&n]);
    let lands = |shell: &mut app::shell::Shell, now: f64| {
        let until = Instant::now() + Duration::from_secs(60);
        while !shell.drain_at(now).iter().any(|o| o.kind == Kind::Audit) {
            assert!(Instant::now() < until, "the audit landed");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    let said = |shell: &app::shell::Shell| app::shown::seen(shell).data().reconciled.expect("a line on the data page");
    let questions = |n: &super::send_gates::Node| ["eth_chainId", "eth_blockNumber", "eth_getLogs", "eth_getBlockByNumber"].iter().map(|m| n.asked(m).len()).sum::<usize>();
    assert_eq!(apply(&mut shell, Action::Audit), Applied::Started(Kind::Audit));
    lands(&mut shell, 10.0);
    assert!(shell.reconciled_at.is_some(), "read from the chain: its time is kept");
    let long_ago = 1_700_000_000;
    shell.reconciled_at = Some(long_ago);
    let head = format!("{} \u{b7} ", app::when::clock_or_day(long_ago, app::when::wall_secs()));
    assert!(said(&shell).starts_with(&head), "{}", said(&shell));
    let asked = questions(&n);
    let _ = app::action::apply_settled(&mut shell, Action::Annotate { subject: String::new(), note_md: "written with no network".into() });
    assert!(shell.audit_stale(), "written since");
    assert!(app::action::recount_audit(&mut shell), "worked out again here");
    lands(&mut shell, 20.0);
    assert_eq!(questions(&n), asked, "the nodes asked nothing");
    assert!(!shell.audit_stale(), "the report is this ledger's");
    assert_eq!(shell.reconciled_at, Some(long_ago), "victim: one who wrote a record with no network and reads that the ledger was reconciled just now");
    assert!(said(&shell).starts_with(&head), "{}", said(&shell));
    assert_eq!(apply(&mut shell, Action::Audit), Applied::Started(Kind::Audit));
    lands(&mut shell, 30.0);
    assert!(questions(&n) > asked, "read from the chain");
    assert!(shell.reconciled_at.is_some_and(|at| at > long_ago), "and now the time moves");
    tidy();
}

#[test]
fn a_confirmed_batch_goes_into_the_report_from_its_own_facts_without_the_chain() {
    if super::alone_in(module_path!(), "a_confirmed_batch_goes_into_the_report_from_its_own_facts_without_the_chain") {
        return;
    }
    let n = node(|m, b| chain(m, b, PLENTY));
    let mut shell = bench("batch-merged", &[&n]);
    let lands = |shell: &mut app::shell::Shell, now: f64| {
        let until = Instant::now() + Duration::from_secs(60);
        while !shell.drain_at(now).iter().any(|o| o.kind == Kind::Audit) {
            assert!(Instant::now() < until, "the audit landed");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    assert_eq!(apply(&mut shell, Action::Audit), Applied::Started(Kind::Audit));
    lands(&mut shell, 10.0);
    let read = shell.audit.clone().expect("a report read from the chain");
    let ids: Vec<String> = shell.queue.items.iter().map(|q| q.id.to_ascii_lowercase()).collect();
    assert!(!ids.is_empty());
    let unanchored = |a: &app::shell::AuditRead| app::auditx::entry_ids(&a.report, zikaron::v2::tokens::Key::Unanchored);
    assert!(ids.iter().all(|id| unanchored(&read).contains(id)), "before the send the batch is unanchored");
    let questions = |n: &super::send_gates::Node| ["eth_chainId", "eth_blockNumber", "eth_getLogs", "eth_getBlockByNumber"].iter().map(|m| n.asked(m).len()).sum::<usize>();
    let asked = questions(&n);
    let me = shell.anchor.expect("the sending key").0;
    let tx = [0x44u8; 32];
    let recs: Vec<zikaron_anchor::scan::AnchorRec> = ids
        .iter()
        .map(|id| {
            let hash: [u8; 32] = zikaron::hexfmt::decode(id).and_then(|b| b.try_into().ok()).expect("an entry id");
            zikaron_anchor::scan::AnchorRec { chain_id: 31337, block_number: 0x41, block_timestamp: 0x65, tx, sender: me, hash, verdict: zikaron::tokens::Verdict::Counted }
        })
        .collect();
    let landed_read = zikaron_anchor::scan::fragment(&zikaron_anchor::scan::Scanned { anchors: recs, basis: Value::Null, candidates: Vec::new() });
    let kept = zikaron_send::batch::Kept { anchors: landed_read.member("anchors").and_then(Value::as_arr).cloned().unwrap_or_default(), single_source: false };
    let landed = |tx: [u8; 32], kept: Option<zikaron_send::batch::Kept>| Done::Anchored {
        tx: zikaron::hexfmt::encode(&tx),
        chain: 31337,
        confirmed: true,
        state: "status 1 · block 65".into(),
        sent: ids.len(),
        dropped: 0,
        queue: Vec::new(),
        gas: None,
        calldata: String::new(),
        stuck: None,
        voided: false,
        waited: 0,
        kept,
        whole: None,
        unbumped: None,
    };
    shell.book_mark += 1;
    app::action::audit_after_send(&mut shell, &landed(tx, Some(kept.clone())));
    lands(&mut shell, 20.0);
    let merged = shell.audit.clone().expect("the report");
    assert_eq!(questions(&n), asked, "the nodes asked nothing");
    assert!(ids.iter().all(|id| !unanchored(&merged).contains(id)), "the batch is anchored in the report: {:?}", merged.report);
    let to = merged.fragment.member("basis").and_then(|b| b.member("chains")).and_then(|c| c.as_arr()).and_then(|c| c.first()).and_then(|c| c.member("toBlock")).cloned();
    assert_eq!(to, Some(Value::Int(0x41)), "the window reaches the batch's block");
    assert_eq!((merged.mark, merged.at), (shell.book_mark, 20.0), "this ledger's, last checked at the receipt's reading");
    assert!(read.at < merged.at, "last checked moved on from the chain read before the send");
    shell.book_mark += 1;
    app::action::audit_after_send(&mut shell, &landed([0x45; 32], None));
    lands(&mut shell, 30.0);
    assert!(questions(&n) > asked, "read from the chain");
    tidy();
}

#[test]
fn a_change_behind_only_for_a_write_here_is_refused_and_worked_out_again_without_the_chain() {
    if super::alone_in(module_path!(), "a_change_behind_only_for_a_write_here_is_refused_and_worked_out_again_without_the_chain") {
        return;
    }
    let n = node(|m, b| chain(m, b, PLENTY));
    let mut shell = bench("change-behind", &[&n]);
    let lands = |shell: &mut app::shell::Shell, now: f64| {
        let until = Instant::now() + Duration::from_secs(60);
        while !shell.drain_at(now).iter().any(|o| o.kind == Kind::Audit) {
            assert!(Instant::now() < until, "the audit landed");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    assert_eq!(apply(&mut shell, Action::Audit), Applied::Started(Kind::Audit));
    lands(&mut shell, 10.0);
    let questions = |n: &super::send_gates::Node| ["eth_chainId", "eth_blockNumber", "eth_getLogs", "eth_getBlockByNumber"].iter().map(|m| n.asked(m).len()).sum::<usize>();
    let asked = questions(&n);
    let _ = app::action::apply_settled(&mut shell, Action::Annotate { subject: String::new(), note_md: "after the audit".into() });
    assert!(shell.audit_stale(), "written since");
    let begin = || Action::Rotate { step: app::action::RotateStep::Begin { source: app::rotatex::Source::SameWords, answers: Vec::new() } };
    match apply(&mut shell, begin()) {
        Applied::Trouble(f) => assert_eq!(f.which(), Some(Known::AuditBehind), "{f:?}"),
        other => panic!("refused as behind: {other:?}"),
    }
    assert!(shell.tasks.in_flight(Kind::Audit), "a self-audit started");
    lands(&mut shell, 20.0);
    assert_eq!(questions(&n), asked, "the nodes asked nothing");
    assert!(!shell.audit_stale() && shell.audit_report_in_step().is_some(), "the report in step");
    match apply(&mut shell, begin()) {
        Applied::Trouble(f) => assert_ne!(f.which(), Some(Known::AuditBehind), "not behind again: {f:?}"),
        _ => {}
    }
    tidy();
}

#[test]
fn a_batch_on_an_earlier_chain_is_offered_again_to_that_chains_registry() {
    if super::alone_in(module_path!(), "a_batch_on_an_earlier_chain_is_offered_again_to_that_chains_registry") {
        return;
    }
    let n = node(|m, b| chain(m, b, PLENTY));
    let main = node(|m, b| if m == "eth_chainId" { super::send_gates::Reply::Result("\"0x7a6a\"".into()) } else { chain(m, b, PLENTY) });
    let mut shell = bench("earlier-chain-batch", &[&n]);
    shell.anchor_wait = Duration::from_millis(300);
    let lands = |shell: &mut app::shell::Shell| {
        let until = Instant::now() + Duration::from_secs(60);
        while shell.tasks.in_flight(Kind::Anchor) {
            assert!(Instant::now() < until, "the wait landed");
            let _ = shell.drain();
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = shell.drain();
    };
    assert!(super::send_gates::send(&mut shell).is_ok(), "the batch went out");
    lands(&mut shell);
    super::write_on(&mut shell.settings, 31338, Some(app::key::Address([0x44; 20])));
    shell.settings.put_chain(zikaron_seal::ground::Chain::new(31337, zikaron_seal::ground::Standing::Earlier, [0x11; 20], 0));
    shell.endpoints.push(app::chainx::Endpoint::at(31338, main.url.clone()));
    shell.stuck = None;
    assert!(app::action::resume(&mut shell).is_ok(), "the wait resumed");
    lands(&mut shell);
    let stuck = shell.stuck.clone().expect("the batch no node holds is offered again");
    assert!(matches!(stuck.offer, app::task::Offer::Unheld { .. }), "{:?}", stuck.offer);
    assert_eq!((stuck.chain, stuck.to), (31337, [0x11; 20]), "offered to the registry of the batch's own chain");
    let sent = n.raws();
    shell.commit_settings(|_| ()).expect("the settings written");
    let home = app::home::Home::bare(shell.home.as_ref().expect("home").root().to_path_buf());
    app::queue::amend(&home, |q| q.items.iter_mut().for_each(|x| x.chain = 31337)).expect("the row on its own chain");
    shell.queue = <app::queue::Queue as app::queue::Kept>::read(&home).expect("the queue");
    assert_eq!((shell.queue.chain, shell.queue.submitted().len()), (31338, 1), "one batch out, on the chain beside the one written to");
    shell.machine.cli_anchor = app::machine::CliAnchor::Send;
    assert!(app::action::await_out(&mut shell).is_ok(), "waited on again");
    lands(&mut shell);
    assert!(n.raws().len() == 2 && n.raws()[1] == sent[0], "victim: one whose home reads two chains and whose batch on the other fell out of the pools: answered not in a block every time, and nothing after it goes: {:?}", shell.faults);
    tidy();
}

#[test]
fn a_batch_two_nodes_do_not_hold_goes_out_again_though_a_third_never_answers() {
    if super::alone_in(module_path!(), "a_batch_two_nodes_do_not_hold_goes_out_again_though_a_third_never_answers") {
        return;
    }
    let (a, b) = (node(|m, b| chain(m, b, PLENTY)), node(|m, b| chain(m, b, PLENTY)));
    let silent = node(|m, b| if m == "eth_chainId" { chain(m, b, PLENTY) } else { super::send_gates::Reply::Error("{\"code\":-32005,\"message\":\"rate limit exceeded\"}".into()) });
    let mut shell = bench("two-of-three", &[&a, &silent, &b]);
    shell.anchor_wait = Duration::from_millis(300);
    shell.machine.cli_anchor = app::machine::CliAnchor::Send;
    let lands = |shell: &mut app::shell::Shell| {
        let until = Instant::now() + Duration::from_secs(60);
        while shell.tasks.in_flight(Kind::Anchor) {
            assert!(Instant::now() < until, "the wait landed");
            let _ = shell.drain();
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = shell.drain();
    };
    let sent = || [a.raws(), b.raws()].concat();
    assert!(super::send_gates::send(&mut shell).is_ok(), "the batch went out");
    lands(&mut shell);
    let first = sent();
    assert!(!first.is_empty() && first.iter().all(|r| *r == first[0]), "one transaction: {first:?}");
    assert!(matches!(shell.stuck.as_ref().map(|s| &s.offer), Some(app::task::Offer::Unheld { .. })), "victim: one whose batch was dropped while one node of the list never answers: nothing is offered: {:?} {:?}", shell.stuck.as_ref().map(|s| &s.offer), shell.faults);
    assert!(app::action::await_out(&mut shell).is_ok(), "waited on again");
    lands(&mut shell);
    let all = sent();
    assert!(all.len() > first.len() && all.iter().all(|r| *r == first[0]), "the same bytes went out again: {all:?}");
    tidy();
}

#[test]
fn a_batch_no_node_holds_goes_out_again_as_the_same_bytes_and_signed_anew_only_past_its_cap() {
    if super::alone_in(module_path!(), "a_batch_no_node_holds_goes_out_again_as_the_same_bytes_and_signed_anew_only_past_its_cap") {
        return;
    }
    let price = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(1_000_000_000));
    let now = price.clone();
    let known = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let says_known = known.clone();
    let last = std::sync::Arc::new(std::sync::Mutex::new(""));
    let to_a_send = last.clone();
    let n = node(move |m, b| match m {
        "eth_sendRawTransaction" if *to_a_send.lock().expect("the answer to a send") == "nothing" => super::send_gates::Reply::Close,
        "eth_sendRawTransaction" if *to_a_send.lock().expect("the answer to a send") == "no" => super::send_gates::Reply::Error("{\"code\":-32000,\"message\":\"insufficient funds for gas * price + value\"}".into()),
        "eth_sendRawTransaction" if says_known.load(std::sync::atomic::Ordering::SeqCst) => super::send_gates::Reply::Error("{\"code\":-32000,\"message\":\"already known\"}".into()),
        "eth_getBlockByNumber" => super::send_gates::Reply::Result(format!("{{\"baseFeePerGas\":\"0x{:x}\",\"number\":\"0x40\",\"timestamp\":\"0x64\"}}", now.load(std::sync::atomic::Ordering::SeqCst))),
        _ => chain(m, b, PLENTY),
    });
    let mut shell = bench("same-bytes-again", &[&n]);
    shell.anchor_wait = Duration::from_millis(300);
    shell.machine.cli_anchor = app::machine::CliAnchor::Send;
    let lands = |shell: &mut app::shell::Shell| {
        let until = Instant::now() + Duration::from_secs(60);
        while shell.tasks.in_flight(Kind::Anchor) {
            assert!(Instant::now() < until, "the wait landed");
            let _ = shell.drain();
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = shell.drain();
    };
    let out = |shell: &app::shell::Shell| {
        use app::queue::Kept as _;
        app::queue::Queue::read(shell.home.as_ref().expect("home")).expect("the queue").submitted().first().map(|(txs, _, _)| txs.len())
    };
    assert!(super::send_gates::send(&mut shell).is_ok(), "the batch went out");
    lands(&mut shell);
    assert_eq!((n.raws().len(), out(&shell)), (1, Some(1)));
    price.store(900_000_000, std::sync::atomic::Ordering::SeqCst);
    assert!(app::action::await_out(&mut shell).is_ok(), "waited on again");
    lands(&mut shell);
    let raws = n.raws();
    assert!(raws.len() == 2 && raws[0] == raws[1], "victim: one whose batch fell out of the pools and whose second transaction a node still holding the first refuses as underpriced: {raws:?}");
    assert_eq!(out(&shell), Some(1), "one transaction still");
    app::action::resume(&mut shell).expect("the wait resumed");
    lands(&mut shell);
    match shell.stuck.as_ref().map(|s| (s.sent, s.offer.clone())) {
        Some((sent, app::task::Offer::Unheld { fees, .. })) => assert!(fees.max_fee * 10 >= sent.max_fee * 11 && fees.priority * 10 >= sent.priority * 11, "resent by hand at the price now: still enough to replace the first: {sent:?} {fees:?}"),
        other => panic!("offered again: {other:?}"),
    }
    known.store(true, std::sync::atomic::Ordering::SeqCst);
    shell.faults.clear();
    assert!(app::action::await_out(&mut shell).is_ok(), "waited on again");
    lands(&mut shell);
    assert!(n.raws().len() == 3 && n.raws()[2] == raws[0] && out(&shell) == Some(1));
    assert!(shell.faults.is_empty(), "victim: one whose node holds the transaction and shows none pending, told it was refused: {:?}", shell.faults);
    known.store(false, std::sync::atomic::Ordering::SeqCst);
    let hash_of = |raw: &str| zikaron::hexfmt::encode(&zikaron::cryptox::keccak256(&zikaron::hexfmt::decode(raw).expect("the bytes sent")));
    let answered = |shell: &app::shell::Shell| shell.failed.get(&Kind::Anchor).map(|f| (f.out().map(str::to_string), app::door::refused(f)));
    for (says, taken) in [("nothing", true), ("no", false)] {
        *last.lock().expect("the answer to a send") = says;
        shell.failed.clear();
        let before = n.raws().len();
        assert!(app::action::await_out(&mut shell).is_ok(), "waited on again");
        lands(&mut shell);
        let raws = n.raws();
        assert!(raws.len() > before && raws.last() == raws.first(), "{says}: the same bytes went out");
        let (tx, reply) = answered(&shell).expect("the send did not land");
        match (taken, &reply) {
            (true, zikaron_glue::door::Reply::Unheard { tx: told, .. }) => assert_eq!((tx.as_deref(), told.as_str()), (Some(hash_of(&raws[0]).as_str()), hash_of(&raws[0]).as_str()), "the transaction handed over, by name"),
            (false, zikaron_glue::door::Reply::Refused { .. }) => assert_eq!(tx, None, "the node said no: a refusal, as before"),
            _ => panic!("{says}: victim: a script told nothing was sent, with no transaction to follow, while one is out: {reply:?}"),
        }
        assert_eq!(out(&shell), Some(1), "{says}: in flight as it was");
    }
    *last.lock().expect("the answer to a send") = "";
    let sent = n.raws().len();
    price.store(5_000_000_000, std::sync::atomic::Ordering::SeqCst);
    assert!(app::action::await_out(&mut shell).is_ok(), "waited on again");
    lands(&mut shell);
    let raws = n.raws();
    assert!(raws.len() == sent + 1 && raws[sent] != raws[0], "its cap below the price now: signed anew");
    assert_eq!(out(&shell), Some(2), "both kept");
    app::action::resume(&mut shell).expect("the wait resumed");
    lands(&mut shell);
    let tx = shell.stuck.as_ref().and_then(|s| s.txs.last().cloned()).expect("offered again");
    *last.lock().expect("the answer to a send") = "nothing";
    shell.failed.clear();
    assert!(matches!(apply(&mut shell, Action::BumpFee { tx, cap: u64::MAX }), Applied::Started(Kind::Anchor)));
    lands(&mut shell);
    let raised = n.raws().last().map(|r| hash_of(r)).expect("the bytes sent");
    assert_eq!((out(&shell), answered(&shell).and_then(|(tx, _)| tx)), (Some(3), Some(raised)), "raised by hand and no answer to the send: the transaction out is named");
    tidy();
}
