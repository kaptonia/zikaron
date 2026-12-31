use super::send_gates::{bench, chain, node, tidy, Node, Reply, PLENTY};
use app::action::{apply, Action, Applied};
use app::fault::{Fault, Known};
use app::lang::{t, Key};
use app::shell::Shell;
use app::shown::Mark;
use app::task::Kind;
use app::watchx::{Item, Light, Row, Say};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const REG_TOO: [u8; 20] = [0x22; 20];

fn that_may_be_silent(up: Arc<AtomicBool>) -> Node {
    node(move |m, b| if up.load(Ordering::SeqCst) { chain(m, b, PLENTY) } else { Reply::Close })
}

fn place(n: &Node) -> String {
    n.url.trim_start_matches("http://").to_string()
}

fn lands(shell: &mut Shell, now: f64) {
    let until = Instant::now() + Duration::from_secs(60);
    while shell.tasks.in_flight(Kind::Audit) {
        shell.drain_at(now);
        assert!(Instant::now() < until, "the check landed");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn checked(shell: &mut Shell, now: f64) {
    assert_eq!(apply(shell, Action::Audit), Applied::Started(Kind::Audit));
    lands(shell, now);
}

fn audit_row(shell: &Shell) -> Row {
    shell.watch_rows().into_iter().find(|r| r.item == Item::AuditLabel).expect("the row")
}

fn told(shell: &Shell) -> Option<String> {
    app::shown::seen(shell).alert_lines(shell.watch_rows()).into_iter().find(|l| l.item == Some(Item::AuditLabel)).map(|l| l.said)
}

fn silent_rows(shell: &Shell) -> Vec<(Mark, Option<String>)> {
    let seen = app::shown::seen(shell);
    seen.audit_body(shell.audit.as_ref().expect("read")).into_iter().filter(|(_, w, _)| w == t(Key::NodesSilent)).map(|(m, _, n)| (m, n)).collect()
}

fn moved(shell: &mut Shell) -> Result<Applied, Fault> {
    match apply(shell, Action::MoveChain { chain: "31338".into() }) {
        Applied::Trouble(f) => Err(f),
        done => Ok(done),
    }
}

#[test]
fn a_node_that_does_not_answer_is_named_by_the_light_the_check_and_the_move_and_none_say_the_ledger_changed() {
    if super::alone_in(module_path!(), "a_node_that_does_not_answer_is_named_by_the_light_the_check_and_the_move_and_none_say_the_ledger_changed") {
        return;
    }
    let up = Arc::new(AtomicBool::new(true));
    let (good, odd) = (node(|m, b| chain(m, b, PLENTY)), that_may_be_silent(up.clone()));
    let mut shell = bench("silent-node", &[&good, &odd]);
    shell
        .commit_settings(|s| s.put_chain(zikaron_seal::ground::Chain { nodes: vec!["http://127.0.0.1:8".into()], ..zikaron_seal::ground::Chain::new(31338, zikaron_seal::ground::Standing::Watch, REG_TOO, 7) }))
        .expect("a chain to move to");
    shell.endpoints = [&good, &odd].iter().map(|n| app::chainx::Endpoint::at(31337, n.url.clone())).collect();
    up.store(false, Ordering::SeqCst);
    checked(&mut shell, 10.0);
    let a = shell.audit.clone().expect("read");
    assert_eq!((a.label.as_str(), a.unanswered.is_empty()), (zikaron::v2::tokens::Label::Complete.as_str(), false), "nothing missing, and not read in full: {:?}", a.unanswered);
    assert_eq!(app::own::silent_in(&a), vec![place(&odd)], "the one that did not answer, not the other: {:?}", a.unanswered);
    let r = audit_row(&shell);
    assert_eq!((r.light, r.gap.map(|g| g.say)), (Light::Warn, Some(Say::AuditUnavailable)), "victim: an author whose node is down and who sees a green light");
    assert!(told(&shell).is_some_and(|x| x.contains(&place(&odd)) && !x.contains(&place(&good))), "{:?}", told(&shell));
    assert_eq!(silent_rows(&shell), vec![(Mark::Warn, Some(place(&odd)))], "the check lists it");
    let strip = app::shown::seen(&shell).strip();
    assert_eq!((strip.mark, strip.state), (Mark::Warn, t(Key::ReadShort)));
    assert!(strip.summary.contains(&place(&odd)), "{}", strip.summary);
    let details = app::shown::seen(&shell).audit_details(&a, 10.0);
    assert!(matches!(&details[0], (k, app::shown::Val::Text(v)) if *k == t(Key::AuditLabel) && v == t(Key::ReadShort)), "and does not say it passed");
    assert!(!shell.audit_in_step(), "what is written and queued goes by the same reading as before");

    let refused = moved(&mut shell).expect_err("held while the reading is short");
    assert_eq!(refused.which(), Some(Known::AuditBehind), "the code stays");
    assert!(refused.human().contains(&place(&odd)), "victim: one sent to check the ledger again, which reads short again: {}", refused.human());
    assert_ne!(refused.human(), t(Key::FaultWhatAuditBehind));
    assert_eq!(refused.next(), t(Key::AuditSilentNext));
    lands(&mut shell, 20.0);
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let (back, said) = app::window::probe_walk(&ctx, shell, app::nav::Place::Settings(app::nav::Section::Network), None, &[app::window::Walk::Press(t(Key::ChainMakeWrite).to_string()), app::window::Walk::Land(Kind::Audit)], 1180.0, 2400.0);
    shell = back;
    let sheet = said.last().expect("the sheet");
    assert!(sheet.iter().any(|x| x == t(Key::ChainMoveTitle)) && sheet.iter().any(|x| x.contains(&place(&odd)) && x.contains(t(Key::AuditSilentNext))), "the move sheet says which: {sheet:?}");

    up.store(true, Ordering::SeqCst);
    checked(&mut shell, 30.0);
    assert!(app::own::silent(&shell).is_empty() && silent_rows(&shell).is_empty() && told(&shell).is_none());
    assert_eq!(audit_row(&shell).light, Light::Ok, "green once it answers");
    let _ = app::action::apply_settled(&mut shell, Action::Annotate { subject: String::new(), note_md: "written since".into() });
    let refused = moved(&mut shell).expect_err("written since the check");
    assert_eq!((refused.which(), refused.human(), refused.next()), (Some(Known::AuditBehind), t(Key::FaultWhatAuditBehind), t(Key::FaultNextAuditBehind).to_string()), "a ledger that did change is said as before");
    lands(&mut shell, 40.0);
    assert!(matches!(moved(&mut shell), Ok(Applied::Moved { .. })), "and then it moves");
    tidy();
}

#[test]
fn the_nodes_said_silent_are_those_of_the_table_the_lines_name() {
    let at = |c: u64, u: &str| app::chainx::Endpoint::at(c, u);
    let table = [at(1, "https://a.example/key-of-mine"), at(1, "https://a.example.net"), at(1, "http://127.0.0.1:80"), at(1, "http://127.0.0.1:8099"), at(10, "https://b.example"), at(10, "https://c.example")];
    let silent = |lines: &[&str]| app::own::silent_among(&table, &lines.iter().map(|x| x.to_string()).collect::<Vec<_>>());
    assert_eq!(silent(&[]), Vec::<String>::new());
    assert_eq!(silent(&["https://a.example: no answer (timed out)"]), ["a.example"], "not the longer name, and nothing after the host");
    assert_eq!(silent(&["https://a.example.net: refused", "https://a.example.net: refused again"]), ["a.example.net"], "once");
    assert_eq!(silent(&["http://127.0.0.1:8099 no answer"]), ["127.0.0.1:8099"], "not the port it begins with");
    assert_eq!(silent(&["chainId=10 UNREACHABLE:x · late"]), ["b.example", "c.example"], "a chain not read: each of its nodes");
    assert_eq!(silent(&["chainId=10 DISAGREE:x · https://b.example"]), ["b.example", "c.example"]);
    assert_eq!(silent(&["https://b.example serves chainId=1"]), ["b.example"], "a chain in a node's own words is not a chain not read");
    assert_eq!(silent(&["chainId=137 NO_ENDPOINT:x"]), [app::readnets::chain_name(137, None)], "a chain with no node set: the chain");
}
