use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use app::action::{apply, Action, Applied};
use app::lang::{fill1, t, Key};
use app::nav::{Place, View};
use app::shell::Shell;
use app::task::{Done, Kind};
use zikaron_ui::egui;

type Frame = Vec<String>;

struct Capture {
    frames: Arc<Mutex<Vec<Frame>>>,
    hold: usize,
    release: Arc<AtomicBool>,
}

fn texts_in(s: &egui::Shape, out: &mut Frame) {
    match s {
        egui::Shape::Text(x) => out.push(x.galley.job.text.clone()),
        egui::Shape::Vec(v) => v.iter().for_each(|x| texts_in(x, out)),
        _ => {}
    }
}

impl egui::Plugin for Capture {
    fn debug_name(&self) -> &'static str {
        "refresh-capture"
    }

    fn output_hook(&mut self, output: &mut egui::FullOutput) {
        let mut frame = Vec::new();
        for c in &output.shapes {
            texts_in(&c.shape, &mut frame);
        }
        let mut frames = self.frames.lock().unwrap();
        frames.push(frame);
        if frames.len() >= self.hold {
            self.release.store(true, Ordering::SeqCst);
        }
    }
}

fn settle(shell: &mut Shell) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    shell.drain();
    while !shell.tasks.flying().is_empty() && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    shell.drain();
}

fn a_home(tag: &str) -> Shell {
    use zikaron_glue::book::{self, Law};
    super::vault_open();
    let ctx = egui::Context::default();
    let mut shell = Shell::boot(zikaron_ui::skin::dress(&ctx));
    shell.reread_vault();
    let base = std::env::temp_dir().join(format!("zk-refresh-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("home");
    super::seated(&mut shell, &root);
    assert!(matches!(apply(&mut shell, Action::OpenHome { root: root.display().to_string() }), Applied::Homed { .. }));
    settle(&mut shell);
    let secret = app::key::load(app::register::account_now().ok().flatten().as_deref()).expect("the vault").expect("a key");
    let author = secret.address().expect("an address").hex();
    let ledger = shell.home.as_ref().expect("a home").ledger().expect("its ledger");
    let lay = |law: Law, kind: &str, seq: u64, prev: Option<&str>, body: zikaron::json::Value| -> String {
        let e = app::entryx::seal_under(law, &secret, kind, seq, prev, body).expect("sealed");
        let name = zikaron_store::EntryName::parse(e.id.trim_start_matches("0x")).expect("a name");
        ledger.append(&name, &e.bytes).expect("laid");
        e.id
    };
    let obj = |m: Vec<(&str, zikaron::json::Value)>| zikaron::json::Value::Obj(m.into_iter().map(|(k, v)| (k.to_string(), v)).collect());
    let st = |x: &str| zikaron::json::Value::Str(x.to_string());
    let g = lay(Law::One, "genesis", 0, None, obj(vec![("statement_md", st("refresh"))]));
    let mode = obj(vec![("mark", st("v1")), ("toolchain", st(&format!("0x{}", "0b".repeat(32))))]);
    let h = lay(Law::One, "history", 1, Some(&g), obj(vec![("content", st(&format!("0x{}", "0a".repeat(32)))), ("mode", mode)]));
    let r = lay(Law::One, zikaron_glue::retraction::ENTRY_TYPE, 2, Some(&h), obj(vec![("note_md", st("gone")), ("subject", st(&h))]));
    let c = lay(Law::One, "succession", 3, Some(&r), book::closing_body(&author, 1, "moved"));
    lay(Law::Two, "genesis", 0, None, book::genesis_body("refresh", Some((&author, &c))));
    let _ = apply(&mut shell, Action::ReadLedger);
    settle(&mut shell);
    assert!(shell.rows_current(), "the table read");
    assert_eq!(app::retractx::old_retractions(&shell.rows.as_ref().expect("rows").0), 1, "the old segment's deletion is in the table");
    shell
}

fn land_a_report(shell: &mut Shell) {
    land_a_report_naming(shell, zikaron::v2::tokens::Key::UnknownType);
}

fn land_another_report(shell: &mut Shell, root: &str) {
    use zikaron::json::Value;
    use zikaron::v2::tokens::Key as T;
    land_this_report(shell, Value::Obj(vec![(T::Root.as_str().to_string(), Value::Str(root.into())), (T::UnknownType.as_str().to_string(), Value::Arr(vec![Value::Str("deletion".into())]))]));
}

fn land_a_report_naming(shell: &mut Shell, item: zikaron::v2::tokens::Key) {
    use zikaron::json::Value;
    land_this_report(shell, Value::Obj(vec![(item.as_str().to_string(), Value::Arr(vec![Value::Str("deletion".into())]))]));
}

fn land_this_report(shell: &mut Shell, report: zikaron::json::Value) {
    let entries = shell.rows.as_ref().map(|(r, _)| r.len()).unwrap_or(0);
    let done = Done::Audited {
        label: zikaron::v2::tokens::Label::Complete.as_str().to_string(),
        complete: true,
        broken: false,
        entries,
        report,
        unanswered: Vec::new(), unproven: Vec::new(),
        asked: 1,
        single_source: true,
        fragment: app::auditx::empty_fragment(),
        recounted: false,
    };
    assert_eq!(shell.tasks.spawn(Kind::Audit, move || Ok(done)), app::task::Spawned::Started);
    settle(shell);
}

const SETTLE: usize = 5;
const HELD: usize = 20;

fn frames(mut shell: Shell, place: Place, n: usize) -> (Shell, Vec<Frame>) {
    let release = Arc::new(AtomicBool::new(false));
    let (rows, strays) = shell.rows.clone().expect("a table held");
    let (handed, r#gen, go) = (shell.handed.clone(), shell.rows_gen, release.clone());
    let upgrade = shell.upgrade.clone().unwrap_or(app::upgradex::Stage::Nothing);
    let started = shell.tasks.spawn(Kind::Ledger, move || {
        while !go.load(Ordering::SeqCst) {
            std::thread::yield_now();
        }
        Ok(Done::Ledger { rows, strays, handed, office: None, upgrade, upgrade_read: false, seats: Default::default(), faces: Default::default(), places: Default::default(), r#gen })
    });
    assert_eq!(started, app::task::Spawned::Started);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    ctx.add_plugin(Capture { frames: seen.clone(), hold: HELD, release });
    let steps = (0..n).map(|_| (0.1, Vec::new())).collect();
    let (mut shell, _) = app::window::probe_shell_input(&ctx, shell, place, steps, 1180.0, 760.0);
    settle(&mut shell);
    if !shell.rows_current() {
        let _ = apply(&mut shell, Action::ReadLedger);
        settle(&mut shell);
    }
    let frames = seen.lock().unwrap().clone();
    (shell, frames)
}

const LEDGER: Place = Place::View(View::Log, 0);

#[test]
fn a_refreshed_table_is_drawn_until_the_new_reading_lands() {
    if super::alone_in(module_path!(), "a_refreshed_table_is_drawn_until_the_new_reading_lands") {
        return;
    }
    let mut shell = a_home("table");
    let n = shell.rows.as_ref().map(|(r, _)| r.len()).expect("rows");
    let count = fill1(Key::U3EntriesTotal, &n.to_string());
    shell.stale_rows();
    assert!(!shell.rows_current() && shell.rows.is_some(), "stale, and still held");
    let (shell, frames) = frames(shell, LEDGER, 30);
    assert!(frames.len() > HELD);
    for (i, f) in frames.iter().enumerate().skip(SETTLE) {
        assert!(f.iter().any(|x| x.contains(&count)), "frame {i}: the table is drawn ({count}): {f:?}");
        assert!(!f.iter().any(|x| x == t(Key::WbNotRead)), "frame {i}: never \"not read\"");
    }
    assert!(shell.rows_current(), "the new reading landed");
}

#[test]
fn the_ledger_state_holds_its_conclusion_while_a_new_report_is_paired() {
    if super::alone_in(module_path!(), "the_ledger_state_holds_its_conclusion_while_a_new_report_is_paired") {
        return;
    }
    let mut shell = a_home("state");
    land_a_report(&mut shell);
    let _ = apply(&mut shell, Action::ReadLedger);
    settle(&mut shell);
    assert_eq!(shell.ledger_ok, Some(true), "judged from one generation: the deletion is this desk's own");
    land_another_report(&mut shell, "one");
    assert!(!shell.rows_current(), "the table waits for its new reading");
    assert_eq!(shell.ledger_ok, Some(true), "the last conclusion stands meanwhile");
    for place in [LEDGER, Place::Home] {
        let (back, frames) = frames(shell, place, 30);
        shell = back;
        assert!(shell.rows_current() && shell.ledger_ok == Some(true), "{place:?}: the held reading landed and the state was judged again (current {}, ok {:?}, flying {:?}, gen {})", shell.rows_current(), shell.ledger_ok, shell.tasks.flying(), shell.rows_gen);
        for (i, f) in frames.iter().enumerate().skip(SETTLE) {
            assert!(!f.iter().any(|x| x.contains(t(Key::V2Abnormal))), "{place:?} frame {i}: never \"problems\": {f:?}");
            assert!(f.iter().any(|x| x.contains(t(Key::V2Normal))), "{place:?} frame {i}: \"normal\" throughout");
        }
        land_another_report(&mut shell, &format!("{place:?}"));
    }
}

#[test]
fn a_report_is_judged_on_what_it_says_alone_and_never_against_a_newer_ledger() {
    if super::alone_in(module_path!(), "a_report_is_judged_on_what_it_says_alone_and_never_against_a_newer_ledger") {
        return;
    }
    let mut shell = a_home("alone");
    land_a_report(&mut shell);
    let _ = apply(&mut shell, Action::ReadLedger);
    settle(&mut shell);
    assert_eq!(shell.ledger_ok, Some(true));
    shell.audit_asked = Some(shell.book_mark);
    shell.book_changed();
    shell.count_here();
    land_a_report(&mut shell);
    assert_ne!(shell.audit.as_ref().map(|a| a.mark), Some(shell.book_mark));
    shell.ledger_ok = None;
    let _ = apply(&mut shell, Action::ReadLedger);
    settle(&mut shell);
    assert!(shell.rows_current(), "the table of the report's generation landed");
    assert_eq!(shell.ledger_ok, None, "an older ledger's report is not counted against the newer table");
    shell.audit_asked = None;
    land_a_report_naming(&mut shell, zikaron::v2::tokens::Key::Missing);
    assert!(!shell.rows_current(), "its table not read yet");
    assert_eq!(shell.ledger_ok, Some(false), "judged on the report alone");
}

#[test]
fn a_ledger_not_moved_has_its_root_and_takes_no_new_entry() {
    if super::alone_in(module_path!(), "a_ledger_not_moved_has_its_root_and_takes_no_new_entry") {
        return;
    }
    use zikaron_glue::book::Law;
    super::vault_open();
    let ctx = egui::Context::default();
    let mut shell = Shell::boot(zikaron_ui::skin::dress(&ctx));
    shell.reread_vault();
    let base = std::env::temp_dir().join(format!("zk-refresh-old-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("home");
    super::seated(&mut shell, &root);
    assert!(matches!(apply(&mut shell, Action::OpenHome { root: root.display().to_string() }), Applied::Homed { .. }));
    settle(&mut shell);
    let secret = app::key::load(app::register::account_now().ok().flatten().as_deref()).expect("the vault").expect("a key");
    let ledger = shell.home.as_ref().expect("a home").ledger().expect("its ledger");
    let st = |x: &str| zikaron::json::Value::Str(x.to_string());
    let g = app::entryx::seal_under(Law::One, &secret, "genesis", 0, None, zikaron::json::Value::Obj(vec![("statement_md".into(), st("old"))])).expect("sealed");
    ledger.append(&zikaron_store::EntryName::parse(g.id.trim_start_matches("0x")).expect("a name"), &g.bytes).expect("laid");
    let mode = zikaron::json::Value::Obj(vec![("mark".into(), st("v1")), ("toolchain".into(), st(&format!("0x{}", "0b".repeat(32))))]);
    let h = app::entryx::seal_under(Law::One, &secret, "history", 1, Some(&g.id), zikaron::json::Value::Obj(vec![("content".into(), st(&format!("0x{}", "0a".repeat(32)))), ("mode".into(), mode)])).expect("sealed");
    ledger.append(&zikaron_store::EntryName::parse(h.id.trim_start_matches("0x")).expect("a name"), &h.bytes).expect("laid");
    assert!(matches!(apply(&mut shell, Action::OpenHome { root: root.display().to_string() }), Applied::Homed { .. }));
    settle(&mut shell);
    assert!(shell.rooted, "an old ledger has its root");
    let before = ledger.pile().expect("the pile").items.len();
    let got = apply(&mut shell, Action::Annotate { subject: String::new(), note_md: "after".into() });
    settle(&mut shell);
    let f = match got {
        Applied::Trouble(f) => f,
        other => panic!("not refused: {other:?}"),
    };
    assert_eq!(f.which(), Some(app::fault::Known::NotMoved), "{} · {}", f.said(), f.tail());
    assert_eq!(ledger.pile().expect("the pile").items.len(), before, "not one entry landed");
}

#[test]
fn an_upgrade_step_queues_without_the_send_card() {
    if super::alone_in(module_path!(), "an_upgrade_step_queues_without_the_send_card") {
        return;
    }
    use zikaron_glue::book::Law;
    super::vault_open();
    let ctx = egui::Context::default();
    let mut shell = Shell::boot(zikaron_ui::skin::dress(&ctx));
    shell.reread_vault();
    let base = std::env::temp_dir().join(format!("zk-upgrade-step-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("home");
    super::seated(&mut shell, &root);
    assert!(matches!(apply(&mut shell, Action::OpenHome { root: root.display().to_string() }), Applied::Homed { .. }));
    settle(&mut shell);
    let secret = app::key::load(app::register::account_now().ok().flatten().as_deref()).expect("the vault").expect("a key");
    let ledger = shell.home.as_ref().expect("a home").ledger().expect("its ledger");
    let st = |x: &str| zikaron::json::Value::Str(x.to_string());
    let g = app::entryx::seal_under(Law::One, &secret, "genesis", 0, None, zikaron::json::Value::Obj(vec![("statement_md".into(), st("old"))])).expect("sealed");
    ledger.append(&zikaron_store::EntryName::parse(g.id.trim_start_matches("0x")).expect("a name"), &g.bytes).expect("laid");
    assert!(matches!(apply(&mut shell, Action::OpenHome { root: root.display().to_string() }), Applied::Homed { .. }));
    settle(&mut shell);
    shell
        .commit_settings(|s| {
            s.put_write_specs(31337, app::key::Address([0x11; 20]), 0, &["31337=http://127.0.0.1:9".to_string()]);
            s.auto_anchor = true;
        })
        .expect("the settings");
    shell.endpoints = app::chainx::nodes_of(&shell.settings);
    super::upgrade_unread::read_with(&mut shell, &secret.address().expect("an address").hex(), &[]);
    assert_eq!(shell.upgrade, Some(app::upgradex::Stage::Anchor { owed: 1 }));
    let (shell, up) = app::window::probe_upgrade_step(shell);
    assert!(!shell.queue.items.is_empty(), "the step queued what it owes: {:?}", shell.faults);
    assert!(!up, "and no send card came up");
}

fn land(shell: &mut Shell, kind: Kind, done: Done) {
    assert_eq!(shell.tasks.spawn(kind, move || Ok(done)), app::task::Spawned::Started);
    settle(shell);
}

fn not_in_a_block_yet(queue: app::queue::Queue) -> Done {
    let at = app::reads::ticket(app::reads::Copies::Queue);
    Done::Anchored { tx: format!("0x{}", "aa".repeat(32)), chain: 31337, confirmed: false, state: String::new(), sent: 0, dropped: 0, queue: Vec::new(), gas: None, calldata: String::new(), stuck: None, voided: false, waited: 0, kept: None, whole: Some((Ok(queue), at)), unbumped: None }
}

#[test]
fn a_reading_that_says_what_the_last_one_said_rebuilds_nothing_and_one_that_differs_does() {
    if super::alone_in(module_path!(), "a_reading_that_says_what_the_last_one_said_rebuilds_nothing_and_one_that_differs_does") {
        return;
    }
    let mut shell = a_home("same-reading");
    let read = |shell: &mut Shell| {
        if !shell.rows_current() {
            let _ = apply(shell, Action::ReadLedger);
            settle(shell);
        }
        assert!(shell.rows_current());
        (shell.rows_gen, shell.book_mark)
    };
    land_a_report(&mut shell);
    let held = read(&mut shell);
    land_a_report(&mut shell);
    assert_eq!((shell.rows_gen, shell.book_mark), held, "the same report: the table built from it stands");
    assert!(shell.rows_current() && shell.audit.as_ref().is_some_and(|a| a.rows_gen == shell.rows_gen));
    land_a_report_naming(&mut shell, zikaron::v2::tokens::Key::Missing);
    assert_ne!(shell.rows_gen, held.0, "victim: a reader whose table keeps an old state after the chain said another");
    let held = read(&mut shell);
    let mut other = shell.queue.clone();
    shell.queue.passed.push("0xqueued".into());
    land_a_report_naming(&mut shell, zikaron::v2::tokens::Key::Missing);
    assert_ne!(shell.rows_gen, held.0, "the queue moved since the table was built: the reading builds it again");
    let _ = read(&mut shell);

    let held = (shell.rows_gen, shell.book_mark);
    let same = shell.queue.clone();
    land(&mut shell, Kind::Anchor, not_in_a_block_yet(same));
    assert_eq!((shell.rows_gen, shell.book_mark), held, "still in no block, the queue as it was: nothing of the ledger moved");
    assert!(matches!(shell.sent, Some(Done::Anchored { confirmed: false, .. })), "the answer itself is kept");
    other.passed.push("0xmoved".into());
    land(&mut shell, Kind::Anchor, not_in_a_block_yet(other.clone()));
    assert_eq!(shell.queue, other);
    assert!(shell.rows_gen != held.0 && shell.book_mark != held.1, "victim: an issuer whose rows keep the state before the queue moved");
}

#[test]
fn the_window_knows_it_holds_the_lock_while_a_write_goes_on_behind() {
    if super::alone_in(module_path!(), "the_window_knows_it_holds_the_lock_while_a_write_goes_on_behind") {
        return;
    }
    let shell = a_home("lock-asked");
    let lock = shell.lock.as_ref().expect("a lock");
    assert!(lock.held());
    let (hand, root) = (lock.hand(), shell.home.as_ref().expect("a home").root().to_path_buf());
    let (begun, begins) = std::sync::mpsc::channel();
    let writing = std::thread::spawn(move || app::lock::settling(Some(&hand), &root, || {
        begun.send(()).expect("told");
        std::thread::sleep(std::time::Duration::from_millis(1_500));
    }));
    begins.recv().expect("the write goes on");
    let asked = std::time::Instant::now();
    assert!(lock.held());
    assert!(asked.elapsed() < std::time::Duration::from_millis(700), "victim: one whose window stands still for as long as the write behind it: {:?}", asked.elapsed());
    writing.join().expect("written").expect("under the lock");
}

#[test]
fn the_proxy_asked_for_every_question_is_the_one_last_written() {
    if super::alone_in(module_path!(), "the_proxy_asked_for_every_question_is_the_one_last_written") {
        return;
    }
    let _shell = a_home("proxy-asked");
    let told = || format!("{:?}", app::machine::proxy_choice(&app::machine::read_face().expect("read")));
    let now = || format!("{:?}", app::machine::proxy_now());
    assert_eq!(now(), told());
    let before = now();
    for to in ["off", "http://127.0.0.1:9", "http://127.0.0.1:19"] {
        app::machine::update(|m| m.proxy = Some(to.to_string())).expect("written");
        assert_eq!(now(), told(), "{to}: at once after the write");
    }
    assert_ne!(now(), before, "the choice did change");
    let at = app::machine::sealed_path().expect("its place");
    let bytes = std::fs::read(&at).expect("the file");
    app::machine::update(|m| m.proxy = Some("off".to_string())).expect("written");
    let off = now();
    std::fs::write(&at, &bytes).expect("another program writes it");
    assert_eq!(now(), told());
    assert_ne!(now(), off, "victim: one who changed the proxy from the command line while the window is open");
}

#[test]
fn faults_told_are_held_up_to_a_bound() {
    let ctx = egui::Context::default();
    let mut shell = Shell::boot(zikaron_ui::skin::dress(&ctx));
    shell.faults.clear();
    let one = |n: usize| app::fault::Fault::known(app::fault::Known::Unreachable, n.to_string());
    for n in 0..app::shell::FAULTS_HELD + 10 {
        shell.faults.push(one(n));
    }
    let told = shell.bound_faults(app::shell::FAULTS_HELD + 5);
    assert_eq!((shell.faults.len(), told), (app::shell::FAULTS_HELD, app::shell::FAULTS_HELD - 5), "the oldest go, the ones not told yet stay");
    assert_eq!(shell.faults.last(), Some(&one(app::shell::FAULTS_HELD + 9)));
    assert_eq!(shell.bound_faults(usize::MAX), usize::MAX);
}

#[test]
fn an_old_ledgers_first_anchors_are_those_asking_every_anchor_in_turn_finds() {
    use zikaron::json::Value;
    use zikaron_glue::book::{self, Law};
    let secret = app::key::generate().expect("a key");
    let me = secret.address().expect("an address").hex().to_ascii_lowercase();
    let st = |x: &str| Value::Str(x.to_string());
    let obj = |m: Vec<(&str, Value)>| Value::Obj(m.into_iter().map(|(k, v)| (k.to_string(), v)).collect());
    let mut seed = 5u64;
    let mut roll = move |n: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % n
    };
    let mut found = 0;
    for _ in 0..12 {
        let mut entries = vec![app::entryx::seal_under(Law::One, &secret, "genesis", 0, None, obj(vec![("statement_md", st("old"))])).expect("sealed")];
        for i in 1..14u64 {
            let up = if roll(5) == 0 { roll(i) as usize } else { i as usize - 1 };
            let mode = obj(vec![("mark", st(&format!("v{i}"))), ("toolchain", st(&format!("0x{}", "0b".repeat(32))))]);
            let prev = entries[up].id.clone();
            entries.push(app::entryx::seal_under(Law::One, &secret, "history", up as u64 + 1, Some(&prev), obj(vec![("content", st(&format!("0x{}", format!("{i:02x}").repeat(32)))), ("mode", mode)])).expect("sealed"));
        }
        let mut anchors: Vec<(u64, u64, u64, String, String)> = (0..roll(16))
            .map(|_| {
                let (chain, block, tx) = (1 + roll(2), roll(3) + 1, roll(2));
                (100 + block + chain, chain, block, format!("0x{}", format!("{:02x}", tx * 100 + chain * 10 + block).repeat(32)), entries[roll(14) as usize].id.clone())
            })
            .collect();
        let mut held = std::collections::BTreeSet::new();
        anchors.retain(|a| held.insert((a.1, a.3.clone(), a.4.clone())));
        let row = |a: &(u64, u64, u64, String, String)| obj(vec![("blockNumber", Value::Int(a.2)), ("blockTimestamp", Value::Int(a.0)), ("chainId", Value::Int(a.1)), ("hash", st(&a.4)), ("sender", st(&me)), ("tx", st(&a.3)), ("verdict", st(zikaron::tokens::Verdict::Counted.as_str()))]);
        let chain = |id: u64| obj(vec![("chainId", Value::Int(id)), ("fromBlock", Value::Int(0)), ("registries", Value::Arr(vec![st(&format!("0x{}", "11".repeat(20)))])), ("senders", Value::Arr(vec![st(&me)])), ("toBlock", Value::Int(9))]);
        let fragment = obj(vec![("anchors", Value::Arr(anchors.iter().map(row).collect())), ("basis", obj(vec![("chains", Value::Arr(vec![chain(1), chain(2)]))]))]);
        let pile: Vec<Vec<u8>> = entries.iter().map(|e| e.bytes.clone()).collect();
        let read = book::read(&pile, &fragment).expect("read");
        assert_eq!(read.form, book::Form::Old);
        let over = |from: &str, id: &str| {
            let mut cur = read.entry(from);
            while let Some(e) = cur {
                if e.id_hex() == id {
                    return true;
                }
                cur = e.prev.as_deref().and_then(|p| read.entry(p));
            }
            false
        };
        for e in &read.entries {
            let id = e.id_hex();
            let want = anchors.iter().filter(|a| over(&a.4, &id)).min_by_key(|a| (a.0, a.1, a.2, a.3.clone())).map(|a| (a.0, a.1, a.2, a.3.clone()));
            let told = read.first.get(&id).map(|f| (f.block_timestamp, f.chain_id, f.block_number, f.tx.clone()));
            assert_eq!(told, want, "{id}: {anchors:?}");
            found += usize::from(told.is_some());
        }
    }
    assert!(found > 40, "the forms held anchors: {found}");
}

#[test]
fn a_measure_pressed_while_the_unlock_counts_is_done_and_unlocking_measures_nothing_more() {
    if super::alone_in(module_path!(), "a_measure_pressed_while_the_unlock_counts_is_done_and_unlocking_measures_nothing_more") {
        return;
    }
    let mut shell = a_home("unlock-counts");
    assert!(shell.items_now.is_some(), "the reminder has its count");
    assert!(shell.archive.is_none(), "what only the data page shows is not measured");
    assert!(shell.take_measure_due(), "the page asks for it when it opens");
    shell.archive_mark = None;
    let root = shell.home.as_ref().expect("a home").root().display().to_string();
    assert!(matches!(apply(&mut shell, Action::OpenHome { root }), Applied::Homed { .. }));
    assert!(shell.counting && shell.tasks.in_flight(Kind::Archive), "the unlock's own count is out");
    assert!(matches!(apply(&mut shell, Action::Measure), Applied::Started(Kind::Archive)));
    settle(&mut shell);
    assert!(shell.archive_now().is_some_and(|a| a.items > 0 && a.bytes > 0), "victim: one who presses measure right after unlocking and is shown nothing: {:?}", shell.archive);
    assert!(!shell.counting && !shell.measure_next);
}

fn reads_a_chain(shell: &mut Shell) {
    shell.commit_settings(|s| {
        s.put_write(31337, app::key::Address([0x11; 20]), 0, vec!["http://127.0.0.1:9".into()]);
        (s.audit_every, s.review_every) = (300, 0);
    }).expect("saved");
    shell.endpoints = app::chainx::nodes_of(&shell.settings);
    shell.machine.cli_alone = None;
    settle(shell);
}

fn idled(shell: Shell, start: f64, secs: f64) -> (Shell, usize) {
    let ctx = egui::Context::default();
    zikaron_ui::skin::dress(&ctx);
    let (shell, i) = app::window::probe_idle(&ctx, shell, Place::Home, start, secs, false, 1180.0, 760.0);
    (shell, i.turns)
}

#[test]
fn a_home_with_no_ledger_is_not_woken_for_an_audit_that_never_starts() {
    if super::alone_in(module_path!(), "a_home_with_no_ledger_is_not_woken_for_an_audit_that_never_starts") {
        return;
    }
    super::vault_open();
    let ctx = egui::Context::default();
    let mut shell = Shell::boot(zikaron_ui::skin::dress(&ctx));
    let base = std::env::temp_dir().join(format!("zk-no-ledger-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    super::seated(&mut shell, &base);
    assert!(matches!(apply(&mut shell, Action::OpenHome { root: base.display().to_string() }), Applied::Homed { .. }));
    reads_a_chain(&mut shell);
    shell.machine.auto_lock = false;
    assert!(!shell.rooted && shell.next_reading_at(0.0).is_none(), "nothing is due where nothing may start");
    let (shell, _) = idled(shell, 1_000.0, 1.0);
    let (shell, short) = idled(shell, 1_002.0, 1.0);
    let (shell, long) = idled(shell, 1_004.0, 4.0);
    assert!(long <= short + 1, "victim: a User's window left open, drawn twice a second for as long as it stands: {short} turns in one second, {long} in four");
    assert_eq!(shell.tasks.starts(Kind::Audit), 0);
    let mut shell = shell;
    shell.machine.auto_lock = true;
    shell.machine.auto_lock_secs = 900;
    assert!(shell.unlocked());
    let (shell, _) = idled(shell, 899.0, 2.5);
    assert!(!shell.unlocked(), "with it on, the window is woken to lock at its time; victim: one who left the desk");
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn a_program_started_on_the_wall_clock_does_not_read_everything_on_its_first_turn() {
    if super::alone_in(module_path!(), "a_program_started_on_the_wall_clock_does_not_read_everything_on_its_first_turn") {
        return;
    }
    use app::turn::{turn, Beat, Open};
    let mut shell = a_home("wall-clock");
    reads_a_chain(&mut shell);
    shell.rooted = true;
    shell.audit_asked = Some(shell.book_mark);
    let now = 1_790_000_000.0;
    shell.resumed_at = now;
    let before = shell.tasks.starts(Kind::Audit);
    let mut beat = Beat::starting(now);
    let t = turn(&mut shell, &mut beat, Open::default(), now, now + 1.0);
    assert_eq!(shell.tasks.starts(Kind::Audit), before, "victim: one who opens the phone and has the whole chain read at once");
    assert!(!t.locked && t.wake.is_some_and(|w| (0.0..=300.0).contains(&w)), "{:?}", t.wake);
    turn(&mut shell, &mut beat, Open::default(), now, now + 301.0);
    assert_eq!(shell.tasks.starts(Kind::Audit), before + 1, "and its time does come");
    settle(&mut shell);
}

#[test]
fn an_audit_still_starts_when_its_time_comes_and_the_window_is_woken_for_it() {
    if super::alone_in(module_path!(), "an_audit_still_starts_when_its_time_comes_and_the_window_is_woken_for_it") {
        return;
    }
    let mut shell = a_home("on-time");
    reads_a_chain(&mut shell);
    shell.rooted = true;
    land_a_report(&mut shell);
    let landed = shell.tasks.landed_at(Kind::Audit).expect("landed");
    assert_eq!(shell.next_reading_at(landed), Some(landed + 300.0), "the wake and the start are one moment");
    assert!(!shell.audit_due(landed + 299.9, 0.0) && shell.audit_due(landed + 300.0, 0.0));
    shell.audit_asked = Some(shell.book_mark);
    let before = shell.tasks.starts(Kind::Audit);
    let (shell, _) = idled(shell, landed + 298.0, 1.0);
    assert_eq!(shell.tasks.starts(Kind::Audit), before, "not a second early");
    let (mut shell, _) = idled(shell, landed + 299.0, 2.5);
    assert_eq!(shell.tasks.starts(Kind::Audit), before + 1, "victim: one whose ledger is no longer checked while the window stands idle");
    settle(&mut shell);
}
