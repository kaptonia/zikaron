use app::action::{apply, Action, Applied};
use app::lang::{t, Key};
use app::nav::{Place, View};
use app::shell::Shell;
use app::task::Kind;
use zikaron::json::Value;
use zikaron_glue::book::{self, Law};
use zikaron_ui::egui;

const REGISTRY: &str = "0x1111111111111111111111111111111111111111";

fn settle(shell: &mut Shell) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    shell.drain();
    while !shell.tasks.flying().is_empty() && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    shell.drain();
}

fn obj(m: Vec<(&str, Value)>) -> Value {
    Value::Obj(m.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn st(x: &str) -> Value {
    Value::Str(x.to_string())
}

fn a_home(tag: &str, steps: usize) -> (Shell, String, Vec<String>) {
    super::vault_open();
    let ctx = egui::Context::default();
    let mut shell = Shell::boot(zikaron_ui::skin::dress(&ctx));
    shell.reread_vault();
    let base = std::env::temp_dir().join(format!("zk-upgrade-unread-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("home");
    super::seated(&mut shell, &root);
    assert!(matches!(apply(&mut shell, Action::OpenHome { root: root.display().to_string() }), Applied::Homed { .. }));
    settle(&mut shell);
    let secret = app::key::load(app::register::account_now().ok().flatten().as_deref()).expect("the vault").expect("a key");
    let me = secret.address().expect("an address").hex();
    let ledger = shell.home.as_ref().expect("a home").ledger().expect("its ledger");
    let mut ids: Vec<String> = Vec::new();
    for n in 0..steps {
        let prev = ids.last().cloned();
        let (law, kind, seq, prev, body) = match n {
            0 => (Law::One, "genesis", 0, None, obj(vec![("statement_md", st("old"))])),
            1 => (Law::One, "history", 1, prev, obj(vec![("content", st(&format!("0x{}", "0a".repeat(32)))), ("mode", obj(vec![("mark", st("v1")), ("toolchain", st(&format!("0x{}", "0b".repeat(32))))]))])),
            2 => (Law::One, "succession", 2, prev, book::closing_body(&me, 1, "moved")),
            _ => (Law::Two, "genesis", 0, None, book::genesis_body("new", Some((&me, prev.as_deref().expect("the closing one"))))),
        };
        let e = app::entryx::seal_under(law, &secret, kind, seq, prev.as_deref(), body).expect("sealed");
        ledger.append(&zikaron_store::EntryName::parse(e.id.trim_start_matches("0x")).expect("a name"), &e.bytes).expect("laid");
        ids.push(e.id);
    }
    assert!(matches!(apply(&mut shell, Action::OpenHome { root: root.display().to_string() }), Applied::Homed { .. }));
    settle(&mut shell);
    shell.commit_settings(|s| s.put_write_specs(31337, app::key::Address([0x11; 20]), 0, &["31337=http://127.0.0.1:9".to_string()])).expect("the settings");
    shell.endpoints = app::chainx::nodes_of(&shell.settings);
    assert!(shell.chain_set() && shell.audit.is_none(), "a chain set, and nothing read of it yet");
    let _ = apply(&mut shell, Action::ReadLedger);
    settle(&mut shell);
    (shell, me, ids)
}

pub(super) fn read_with(shell: &mut Shell, me: &str, on_chain: &[String]) {
    let anchors = on_chain.iter().zip(1u64..).map(|(id, n)| {
        obj(vec![("blockNumber", Value::Int(n)), ("blockTimestamp", Value::Int(100 + n)), ("chainId", Value::Int(31337)), ("hash", st(id)), ("sender", st(me)), ("tx", st(&format!("0x{n:064x}"))), ("verdict", st("counted"))])
    });
    let chain = obj(vec![("chainId", Value::Int(31337)), ("fromBlock", Value::Int(0)), ("registries", Value::Arr(vec![st(REGISTRY)])), ("senders", Value::Arr(vec![st(me)])), ("toBlock", Value::Int(1000))]);
    let fragment = obj(vec![("anchors", Value::Arr(anchors.collect())), ("basis", obj(vec![("chains", Value::Arr(vec![chain]))]))]);
    let items = shell.home.as_ref().expect("a home").ledger().expect("its ledger").pile().expect("the pile").items;
    let read = book::read(&items, &fragment).expect("read");
    shell.audit = Some(app::shell::AuditRead {
        label: read.label.as_str().to_string(),
        complete: read.label.as_str() == zikaron::v2::tokens::Label::Complete.as_str(),
        broken: false,
        entries: read.entries.len(),
        report: read.merged(),
        unanswered: Vec::new(),
        unproven: Vec::new(),
        asked: 1,
        single_source: true,
        fragment,
        at: 0.0,
        mark: shell.book_mark,
        seen: None,
        rows_gen: shell.rows_gen,
        nodes: shell.endpoints.clone(),
    });
    shell.stale_rows();
    let _ = apply(shell, Action::ReadLedger);
    settle(shell);
}

#[derive(Debug, PartialEq, Eq)]
struct Seen {
    row: bool,
    reading: bool,
    price_asked: bool,
    more_queued: usize,
    queued: usize,
}

fn look(mut shell: Shell) -> (Shell, Seen) {
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let (back, page) = app::window::probe_face(&ctx, shell, Place::View(View::Log, 0), 1180.0, 760.0);
    let row = page.texts.iter().any(|x| x == t(Key::UpPending));
    shell = back;
    settle(&mut shell);
    shell.failed.clear();
    let (back, sheet) = app::window::probe_upgrade_press(&ctx, shell, 10, 1180.0, 760.0);
    shell = back;
    settle(&mut shell);
    assert!(!sheet.pressed, "with no price the key is not there to press");
    let price_asked = shell.failed.contains_key(&Kind::Rotate);
    let before = shell.queue.items.len();
    let _ = apply(&mut shell, Action::Upgrade);
    settle(&mut shell);
    let queued = shell.queue.items.len();
    let more_queued = queued - before;
    (shell, Seen { queued, row, reading: sheet.before.iter().any(|x| x == t(Key::PeekReading)), price_asked, more_queued })
}

#[test]
fn a_ledger_moved_long_ago_is_not_said_to_wait_while_its_chain_has_not_been_read() {
    if super::alone_in(module_path!(), "a_ledger_moved_long_ago_is_not_said_to_wait_while_its_chain_has_not_been_read") {
        return;
    }
    let (shell, me, ids) = a_home("done", 4);
    let (mut shell, seen) = look(shell);
    println!("moved and on chain, the chain not read: {seen:?}");
    assert_eq!(seen, Seen { row: false, reading: true, price_asked: false, more_queued: 0, queued: 0 }, "victim: one told their ledger still waits to move, whose \"Continue\" queues an entry already on chain a second time");
    read_with(&mut shell, &me, &ids);
    assert_eq!(shell.upgrade.as_ref().map(|s| s.as_str()), Some("done"));
    let (_, seen) = look(shell);
    assert_eq!((seen.row, seen.more_queued), (false, 0), "read, and moved: nothing waits");
}

#[test]
fn a_ledger_that_does_wait_says_so_at_every_step_once_its_chain_is_read() {
    if super::alone_in(module_path!(), "a_ledger_that_does_wait_says_so_at_every_step_once_its_chain_is_read") {
        return;
    }
    for (laid, on, stage) in [(2, 1, "anchor"), (2, 2, "close"), (3, 2, "closing"), (3, 3, "continue"), (4, 3, "continuing")] {
        let (mut shell, me, ids) = a_home(stage, laid);
        read_with(&mut shell, &me, &ids[..on]);
        assert_eq!(shell.upgrade.as_ref().map(|s| s.as_str()), Some(stage));
        let (_, seen) = look(shell);
        println!("{stage}, the chain read: {seen:?}");
        assert!(seen.row && seen.price_asked && seen.queued > 0, "{stage}: said, priced, and its next step queued: {seen:?}");
    }
}
