use app::action::{apply, Action, Applied};
use app::shell::Shell;
use std::path::{Path, PathBuf};
use zikaron_glue::door::{Reply, Request};

const PIN: &str = "27618394";

struct Bench {
    root: PathBuf,
    machine: PathBuf,
    home: PathBuf,
}

impl Bench {
    fn new(tag: &str) -> (Bench, Shell) {
        super::vault_open();
        let base = if std::env::temp_dir().as_os_str().len() <= 40 { std::env::temp_dir() } else { PathBuf::from("/tmp") };
        let root = base.join(format!("zkdr-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let home = root.join("h");
        let machine = app::home::machine_dir().expect("machine");
        std::fs::create_dir_all(&machine).expect("machine");
        let mut shell = boot();
        let home = home_with_genesis(&mut shell, &home);
        shell.drain();
        (Bench { root, machine, home }, shell)
    }

    fn place(&self) -> PathBuf {
        zikaron_glue::door::place(&self.machine, &self.home)
    }

    fn ask(&self, verb: &str, args: &[(&str, &str)]) -> Request {
        Request { verb: verb.into(), home: self.home.display().to_string(), args: args.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn boot() -> Shell {
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = Shell::boot(zikaron_ui::skin::dress(&ctx));
    shell.reread_vault();
    shell
}

fn home_with_genesis(shell: &mut Shell, at: &Path) -> PathBuf {
    super::seated(shell, at);
    let opened = apply(shell, Action::OpenHome { root: at.display().to_string() });
    assert!(matches!(opened, Applied::Homed { .. }), "{opened:?}");
    let made = apply(shell, Action::Genesis { statement: "一本账的开端".into() });
    assert!(matches!(made, Applied::Genesised { .. }), "{made:?}");
    std::fs::canonicalize(at).expect("home")
}

fn send(place: &Path, bytes: Vec<u8>) -> std::thread::JoinHandle<Option<Vec<u8>>> {
    let place = place.to_path_buf();
    std::thread::spawn(move || {
        let mut s = zikaron_os::door::connect(&place).ok()?;
        zikaron_glue::door::put(&mut s, &bytes).ok()?;
        zikaron_glue::door::take(&mut s).ok()
    })
}

fn served(shell: &mut Shell, h: std::thread::JoinHandle<Option<Vec<u8>>>) -> Option<Reply> {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !h.is_finished() && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    h.join().ok().flatten().and_then(|b| Reply::of_bytes(&b))
}

fn own_marks(from: usize) -> Vec<&'static str> {
    let all: Vec<&str> = app::trace::ring().into_iter().skip(from.saturating_sub(app::trace::dropped())).collect();
    let first = all.iter().position(|m| *m == app::feature::Feature::W1.id()).unwrap_or(all.len());
    all[first..].to_vec()
}

fn settle(shell: &mut Shell) {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    shell.drain();
    while !shell.tasks.flying().is_empty() && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

fn head(shell: &Shell) -> (u64, String) {
    app::ledgerx::head(shell.home.as_ref().expect("a home")).expect("head").expect("an entry")
}

fn entry_bytes(shell: &Shell, id: &str) -> Vec<u8> {
    let pile = shell.home.as_ref().expect("home").ledger().expect("ledger").pile().expect("pile");
    pile.items.into_iter().find(|b| zikaron::hexfmt::encode(&zikaron::entry::entry_id(b)).eq_ignore_ascii_case(id)).expect("the entry")
}

#[test]
fn the_door_follows_the_lock_and_the_home() {
    if super::alone_in(module_path!(), "the_door_follows_the_lock_and_the_home") {
        return;
    }
    let (b, mut shell) = Bench::new("follows");
    let at = b.place();
    assert!(zikaron_os::door::connect(&at).is_ok(), "unlocked and writing: the door is open");
    answers!(apply(&mut shell, Action::Lock), Applied::LockedUp);
    assert!(shell.door.is_none());
    assert_eq!(zikaron_os::door::connect(&at).err().map(|e| e.kind()), Some(std::io::ErrorKind::NotFound), "locked: nobody at the door");
    answers!(app::action::apply_settled(&mut shell, Action::Unlock { pin: PIN.into() }), Applied::Unlocked);
    shell.drain();
    assert!(zikaron_os::door::connect(&at).is_ok(), "unlocked again: the door is back");
    let other = home_with_genesis(&mut shell, &b.root.join("h2"));
    shell.drain();
    assert_eq!(zikaron_os::door::connect(&at).err().map(|e| e.kind()), Some(std::io::ErrorKind::NotFound), "the first home's door is shut");
    assert!(zikaron_os::door::connect(&zikaron_glue::door::place(&b.machine, &other)).is_ok(), "the open home has the door");
    apply(&mut shell, Action::Quit);
    shell.drain();
    assert!(shell.door.is_none() && zikaron_os::door::connect(&zikaron_glue::door::place(&b.machine, &other)).is_err(), "quit: shut");
    {
        let (left, _never_closed) = zikaron_os::door::listen(&b.place()).expect("left behind");
        drop(left);
        let mut again = boot();
        let _ = apply(&mut again, Action::OpenHome { root: b.home.display().to_string() });
        again.drain();
        assert!(again.door.is_some() && zikaron_os::door::connect(&b.place()).is_ok(), "a door left behind gave way");
    }
}

#[test]
fn a_reader_keeps_no_door() {
    if super::alone_in(module_path!(), "a_reader_keeps_no_door") {
        return;
    }
    let (b, shell) = Bench::new("reader");
    let mut second = boot();
    let opened = apply(&mut second, Action::OpenHome { root: b.home.display().to_string() });
    assert!(matches!(opened, Applied::Homed { mode: app::lock::Mode::Reader, .. }), "{opened:?}");
    second.drain();
    assert!(second.door.is_none(), "a reader opens no door");
    assert!(shell.door.is_some());
}

#[test]
fn a_request_is_done_by_the_action_layer_as_a_click_is() {
    if super::alone_in(module_path!(), "a_request_is_done_by_the_action_layer_as_a_click_is") {
        return;
    }
    let (b, mut shell) = Bench::new("same");
    let (_, genesis) = head(&shell);
    let first = b.home.clone();
    let twin = home_with_genesis(&mut shell, &b.root.join("twin"));
    settle(&mut shell);
    let marks = app::trace::ring().len() + app::trace::dropped();
    let pressed = apply(&mut shell, Action::Annotate { subject: genesis.clone(), note_md: "n".into() });
    let pressed_marks = own_marks(marks);
    let Applied::Annotated(pressed_id) = pressed else { panic!("{pressed:?}") };
    let pressed_bytes = entry_bytes(&shell, &pressed_id);
    assert_ne!(twin, first);
    super::seat_home(&first);
    let _ = apply(&mut shell, Action::OpenHome { root: first.display().to_string() });
    settle(&mut shell);
    shell.door_told.clear();
    let marks = app::trace::ring().len() + app::trace::dropped();
    let h = send(&b.place(), b.ask("annotate", &[("subject", &genesis), ("note", "n")]).to_bytes());
    let reply = served(&mut shell, h).expect("answered");
    let door_marks = own_marks(marks);
    let (seq, id) = head(&shell);
    let ledger = shell.home.as_ref().unwrap().dir(app::home::Slot::Ledger).display().to_string();
    assert_eq!(reply, Reply::Wrote { entry_id: id.clone(), ledger, seq });
    assert_eq!(seq, 1);
    assert_eq!(entry_bytes(&shell, &id), pressed_bytes, "the same bytes, pressed or through the door");
    assert!(!pressed_marks.is_empty(), "the action dropped its marks");
    assert_eq!(door_marks, pressed_marks, "the same trace marks");
    assert!(matches!(shell.door_told.as_slice(), [Applied::Annotated(x)] if *x == id), "the window tells it as a click's: {:?}", shell.door_told);
}

#[test]
fn each_writing_verb_lands_its_entry() {
    if super::alone_in(module_path!(), "each_writing_verb_lands_its_entry") {
        return;
    }
    let (b, mut shell) = Bench::new("each");
    super::venue::in_venue(&mut shell, &super::venue::venue());
    let ask = |shell: &mut Shell, q: Request| served(shell, send(&b.place(), q.to_bytes())).expect("answered");
    let refused_code = |r: &Reply| match r {
        Reply::Refused { code, .. } => code.clone(),
        other => format!("{other:?}"),
    };
    assert_eq!(refused_code(&ask(&mut shell, b.ask("init", &[("statement", "again")]))), app::fault::Known::AlreadyRooted.as_str());
    let file = b.root.join("work.txt");
    std::fs::write(&file, b"the work").expect("file");
    let r = ask(&mut shell, b.ask("history", &[("file", &file.display().to_string()), ("note", "a work")]));
    let Reply::Wrote { entry_id: work_entry, seq, .. } = r.clone() else { panic!("{r:?}") };
    assert_eq!(seq, 1);
    let body = zikaron::json::parse(&entry_bytes(&shell, &work_entry)).expect("json");
    let content = body.member("body").and_then(|x| x.member("content")).and_then(|x| x.as_str()).unwrap_or_default().to_string();
    assert_eq!(content, zikaron::hexfmt::encode(&zikaron_glue::recording::content_of(b"the work")), "recorded by the convention");
    let work = content;
    let me = shell.anchor.map(|a| a.hex()).unwrap_or_default();
    let grantee = format!("0x{}", "ab".repeat(20));
    let r = ask(&mut shell, b.ask("grant", &[("grantee", &grantee), ("work", &work), ("terms", &format!("0x{}", "cd".repeat(32))), ("window-from", "1"), ("window-to", "9"), ("scope", "s")]));
    let Reply::Wrote { entry_id: grant, seq, .. } = r.clone() else { panic!("grant: {r:?}") };
    assert_eq!(seq, 2);
    let r = ask(&mut shell, b.ask("revoke", &[("grant", &grant), ("case", &format!("0x{}", "ef".repeat(32)))]));
    assert!(matches!(&r, Reply::Noticed { withdrawn: true, notice, .. } if notice == "counted"), "revoke: {r:?}");
    assert_eq!(head(&shell).0, 3, "the revocation entry landed");
    let r = ask(&mut shell, b.ask("retract", &[("subject", &work_entry), ("note", "gone")]));
    assert!(matches!(r, Reply::Wrote { seq: 4, .. }), "retract: {r:?}");
    let before = head(&shell);
    let r = ask(&mut shell, b.ask("migrate", &[]));
    assert!(matches!(&r, Reply::Done { answer } if answer.contains(r#""stage":"nothing""#)), "migrate: a ledger in the law in force answers its stage and writes nothing: {r:?}");
    assert_eq!(head(&shell), before, "nothing written");
    assert!(!me.is_empty());
    let r = ask(&mut shell, b.ask("retract", &[("subject", "not-an-id")]));
    assert!(matches!(&r, Reply::RuleRefused { rule: zikaron_glue::door::Rule::Retraction, token: Some(t), .. } if t == "E_RETRACT_SHAPE"), "{r:?}");
}

#[test]
fn what_does_not_read_is_answered_and_the_door_stays_open() {
    if super::alone_in(module_path!(), "what_does_not_read_is_answered_and_the_door_stays_open") {
        return;
    }
    let (b, mut shell) = Bench::new("unread");
    let code = |r: Option<Reply>| match r {
        Some(Reply::Refused { code, .. }) => code,
        other => format!("{other:?}"),
    };
    let unread = app::fault::Known::DoorUnread.as_str();
    assert_eq!(code(served(&mut shell, send(&b.place(), b.ask("scan", &[]).to_bytes()))), unread, "a verb not done through the door");
    assert_eq!(code(served(&mut shell, send(&b.place(), b"{\"form\":\"other\"}".to_vec()))), unread, "not the door's form");
    let place = b.place();
    let over = std::thread::spawn(move || {
        use std::io::Write;
        let mut s = zikaron_os::door::connect(&place).ok()?;
        s.write_all(&((zikaron_glue::door::CAP + 1) as u32).to_be_bytes()).ok()?;
        zikaron_glue::door::take(&mut s).ok()
    });
    assert_eq!(code(served(&mut shell, over)), unread, "over the size");
    drop(zikaron_os::door::connect(&b.place()).expect("in"));
    let silent = zikaron_os::door::connect(&b.place()).expect("in");
    let started = std::time::Instant::now();
    let r = served(&mut shell, send(&b.place(), b.ask("annotate", &[("note", "after")]).to_bytes()));
    assert!(matches!(r, Some(Reply::Wrote { .. })), "{r:?}");
    assert!(started.elapsed() >= app::door::REQUEST_WAIT - std::time::Duration::from_millis(500), "the one who said nothing was waited for, no longer");
    drop(silent);
}

#[test]
fn two_at_once_are_done_in_turn() {
    if super::alone_in(module_path!(), "two_at_once_are_done_in_turn") {
        return;
    }
    let (b, mut shell) = Bench::new("two");
    let one = send(&b.place(), b.ask("annotate", &[("note", "one")]).to_bytes());
    let two = send(&b.place(), b.ask("annotate", &[("note", "two")]).to_bytes());
    let mut seqs = Vec::new();
    for h in [one, two] {
        match served(&mut shell, h) {
            Some(Reply::Wrote { seq, .. }) => seqs.push(seq),
            other => panic!("{other:?}"),
        }
    }
    seqs.sort();
    assert_eq!(seqs, vec![1, 2]);
}

#[test]
fn a_request_waiting_when_the_desktop_locks_is_told_it_closed() {
    if super::alone_in(module_path!(), "a_request_waiting_when_the_desktop_locks_is_told_it_closed") {
        return;
    }
    let (b, mut shell) = Bench::new("lockwait");
    let (tx, rx) = std::sync::mpsc::channel();
    let tx = std::sync::Mutex::new(tx);
    shell.door_waker = Some(std::sync::Arc::new(move || {
        let _ = tx.lock().map(|t| t.send(()));
    }));
    let _ = apply(&mut shell, Action::Lock);
    answers!(app::action::apply_settled(&mut shell, Action::Unlock { pin: PIN.into() }), Applied::Unlocked);
    shell.drain();
    let before = head(&shell);
    let h = send(&b.place(), b.ask("annotate", &[("note", "late")]).to_bytes());
    rx.recv_timeout(std::time::Duration::from_secs(30)).expect("the frame was woken when the request came");
    let _ = apply(&mut shell, Action::Lock);
    let r = h.join().ok().flatten().and_then(|x| Reply::of_bytes(&x));
    assert_eq!(r, Some(Reply::Closed));
    answers!(app::action::apply_settled(&mut shell, Action::Unlock { pin: PIN.into() }), Applied::Unlocked);
    assert_eq!(head(&shell), before, "nothing of it was written");
}

fn in_hand(shell: &mut Shell, verb: &str, args: &[(&str, &str)], doing: impl FnOnce(std::sync::mpsc::Sender<Reply>) -> app::door::Doing) -> std::sync::mpsc::Receiver<Reply> {
    let (tx, rx) = std::sync::mpsc::channel();
    shell.door_asked = Some((verb.into(), args.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()));
    shell.door_doing = Some(doing(tx));
    rx
}

fn unsure(r: Option<Reply>, verb: &str, look: &str) -> bool {
    matches!(r, Some(Reply::Refused { code, tail, network: true, next: Some((zh, en)), .. }) if code == app::fault::Known::OutcomeLost.as_str() && tail == verb && zh.contains(look) && en.contains(look))
}

#[test]
fn a_command_begun_when_the_desktop_locks_is_told_it_may_have_gone_out_and_one_not_begun_that_it_closed() {
    if super::alone_in(module_path!(), "a_command_begun_when_the_desktop_locks_is_told_it_may_have_gone_out_and_one_not_begun_that_it_closed") {
        return;
    }
    use app::door::Doing;
    let (b, mut shell) = Bench::new("cut");
    let unlock = |shell: &mut Shell| {
        answers!(app::action::apply_settled(shell, Action::Unlock { pin: PIN.into() }), Applied::Unlocked);
        shell.drain();
        assert!(shell.door.is_some());
    };
    let sent = in_hand(&mut shell, "anchor", &[], |answer| Doing::Send { answer, serial: 9_001, held: Vec::new() });
    let _ = apply(&mut shell, Action::Lock);
    assert!(unsure(sent.try_recv().ok(), "anchor", "anchor-resume"), "victim: a program told the desktop had closed, which sends the same thing a second time");
    unlock(&mut shell);
    let measured = in_hand(&mut shell, "anchor", &[], |answer| Doing::Estimate { answer, count: 1, serial: 9_002 });
    let _ = apply(&mut shell, Action::Lock);
    assert_eq!(measured.try_recv().ok(), Some(Reply::Closed), "still being estimated: nothing had gone out");
    unlock(&mut shell);
    for (verb, args, reads) in [("tail-check", vec![], true), ("kit-verify", vec![("kit", "k")], true), ("kit-verify", vec![("kit", "k"), ("originals-to", "d")], false), ("a-verb-added-later", vec![], false)] {
        let rx = in_hand(&mut shell, verb, &args, |answer| Doing::Kit { answer, serial: 9_003 });
        let _ = apply(&mut shell, Action::Lock);
        let r = rx.try_recv().ok();
        match reads {
            true => assert_eq!(r, Some(Reply::Closed), "{verb}: a reading cut off changed nothing"),
            false => assert!(unsure(r.clone(), verb, ""), "{verb} {args:?}: not known to be a reading, so not said to be undone: {r:?}"),
        }
        unlock(&mut shell);
    }
    let quit = in_hand(&mut shell, "chain-bridge", &[], |answer| Doing::Landing { answer, serial: 9_004, kind: app::task::Kind::BridgeSend, verb: None, args: Vec::new() });
    apply(&mut shell, Action::Quit);
    assert!(unsure(quit.try_recv().ok(), "chain-bridge", "chain-bridge-list"), "quitting waits for nothing either");
    drop(b);
}

#[test]
fn a_command_begun_when_another_home_opens_is_answered_before_the_door_shuts() {
    if super::alone_in(module_path!(), "a_command_begun_when_another_home_opens_is_answered_before_the_door_shuts") {
        return;
    }
    use app::door::Doing;
    let (b, mut shell) = Bench::new("moved");
    let first = b.place();
    let rx = in_hand(&mut shell, "anchor", &[], |answer| Doing::Send { answer, serial: 9_005, held: Vec::new() });
    let _ = home_with_genesis(&mut shell, &b.root.join("h2"));
    shell.drain();
    assert!(rx.try_recv().is_err() && zikaron_os::door::connect(&first).is_ok(), "the vault is open and the send goes on: the door waits for it");
    shell.door_turn(&[app::task::Outcome { kind: app::task::Kind::Anchor, serial: 9_005, result: Ok(app::task::Done::Submitted { tx: "0xgone".into(), chain: 31337, url: app::chainx::NodeAddr::new("http://127.0.0.1:1"), ids: Vec::new(), gas: None, queue: Default::default(), held: Vec::new() }), epoch: 0, stale: true, earlier: true, nodes: 0, renoded: false, cut_short: false, seen: None, part: false }]);
    assert_eq!(rx.try_recv().ok(), Some(Reply::NotYet { tx: "0xgone".into(), waited: 0 }), "with what became of it");
    assert_eq!(zikaron_os::door::connect(&first).err().map(|e| e.kind()), Some(std::io::ErrorKind::NotFound), "then the first home's door is shut");
    let gate = in_hand(&mut shell, "grant", &[], |answer| Doing::Gate { answer, serial: 9_006, verb: None, args: Vec::new() });
    let _ = apply(&mut shell, Action::OpenHome { root: b.home.display().to_string() });
    shell.drain();
    assert!(unsure(gate.try_recv().ok(), "grant", ""), "one that would be written into the home now open is not waited for");
}

#[test]
fn anchor_goes_the_way_the_setting_says() {
    if super::alone_in(module_path!(), "anchor_goes_the_way_the_setting_says") {
        return;
    }
    let (b, mut shell) = Bench::new("anchor");
    let code = |r: Option<Reply>| match r {
        Some(Reply::Refused { code, .. }) => code,
        other => format!("{other:?}"),
    };
    let empty = b.root.join("empty");
    let _ = apply(&mut shell, Action::OpenHome { root: empty.display().to_string() });
    settle(&mut shell);
    let empty_place = zikaron_glue::door::place(&b.machine, &std::fs::canonicalize(&empty).expect("empty"));
    let empty_ask = Request { verb: "anchor".into(), home: empty.display().to_string(), args: Vec::new() };
    assert_eq!(shell.queue.sendable(), 0);
    assert_eq!(code(served(&mut shell, send(&empty_place, empty_ask.to_bytes()))), app::fault::Known::QueueEmpty.as_str(), "nothing queued");
    let _ = apply(&mut shell, Action::OpenHome { root: b.home.display().to_string() });
    settle(&mut shell);
    let file = b.root.join("w.txt");
    std::fs::write(&file, b"w").expect("file");
    let before = shell.queue.sendable();
    assert!(matches!(served(&mut shell, send(&b.place(), b.ask("history", &[("file", &file.display().to_string())]).to_bytes())), Some(Reply::Wrote { .. })));
    let queued = shell.queue.sendable();
    assert_eq!(queued, before + 1, "the record is queued as a click's is");
    answers!(apply(&mut shell, Action::SetCliAnchor { to: app::machine::CliAnchor::Queue }), Applied::CliAnchorSet(app::machine::CliAnchor::Queue));
    assert_eq!(app::machine::read().expect("reads").cli_anchor, app::machine::CliAnchor::Queue, "written to the machine settings");
    let q_before = shell.queue.clone();
    shell.door_told.clear();
    assert_eq!(served(&mut shell, send(&b.place(), b.ask("anchor", &[]).to_bytes())), Some(Reply::Queued { count: queued as u64 }));
    assert_eq!(shell.queue, q_before, "nothing sent, the queue as it was");
    assert!(matches!(shell.door_told.as_slice(), [Applied::SendAsked { count }] if *count == queued), "the request is told: {:?}", shell.door_told);
    let (_, less) = app::queue::amend(&app::home::Home::bare(b.home.clone()), |q| {
        q.items.pop();
    }).expect("one row fewer");
    shell.queue = less;
    assert!(shell.queue_uncovered_now(), "an entry of the ledger the queue does not hold");
    assert_eq!(served(&mut shell, send(&b.place(), b.ask("anchor", &[]).to_bytes())), Some(Reply::Queued { count: queued as u64 - 1 }), "no node to ask what is owed: the count in hand");
    shell.queue = app::queue::amend(&app::home::Home::bare(b.home.clone()), |q| q.items = q_before.items.clone()).expect("as it was").1;
    answers!(apply(&mut shell, Action::SetCliAnchor { to: app::machine::CliAnchor::Send }), Applied::CliAnchorSet(_));
    let r = served(&mut shell, send(&b.place(), b.ask("anchor", &[]).to_bytes()));
    assert_eq!(code(r), app::fault::Known::NoChainId.as_str(), "sent the send key's way: the estimate first, refused by its name");
}

#[test]
fn a_record_package_through_the_door_is_the_desktops_export() {
    if super::alone_in(module_path!(), "a_record_package_through_the_door_is_the_desktops_export") {
        return;
    }
    let (b, mut shell) = Bench::new("kit");
    let out = b.root.join("kit-out");
    let pressed = match apply(&mut shell, Action::ExportKit { from: String::new(), to: String::new(), ids: String::new(), attach: String::new(), note: "n".into(), out: out.display().to_string(), form: "folder".into(), recipient: String::new(), recipient_key: String::new(), originals: "none".into(), companion: true, since: String::new(), until: String::new(), leave_out: Vec::new() }) {
        Applied::Trouble(f) => f.which().map(|k| k.as_str().to_string()).unwrap_or_default(),
        other => panic!("{other:?}"),
    };
    let r = served(&mut shell, send(&b.place(), b.ask("kit-export", &[("out", &out.display().to_string()), ("note", "n")]).to_bytes()));
    assert!(matches!(&r, Some(Reply::Refused { code, .. }) if *code == pressed), "{r:?} against {pressed}");
    assert!(!out.exists(), "nothing written");
}

#[cfg(unix)]
#[test]
fn a_door_that_cannot_open_is_kept_by_name() {
    if super::alone_in(module_path!(), "a_door_that_cannot_open_is_kept_by_name") {
        return;
    }
    let (b, mut shell) = Bench::new("taken");
    let _ = apply(&mut shell, Action::Lock);
    std::fs::write(b.place(), b"not a door").expect("taken");
    answers!(app::action::apply_settled(&mut shell, Action::Unlock { pin: PIN.into() }), Applied::Unlocked);
    for _ in 0..5 {
        shell.drain();
    }
    let kept = shell.door_shut.as_ref().map(|(h, f)| (std::fs::canonicalize(h).unwrap_or_else(|_| h.clone()), f.which()));
    assert_eq!(kept, Some((b.home.clone(), Some(app::fault::Known::DoorShut))), "kept by name as the shell's reading");
    assert!(shell.faults.iter().all(|f| f.which() != Some(app::fault::Known::DoorShut)), "never among the troubles: nobody pressed anything");
    assert!(shell.door.is_none());
    assert!(matches!(shell.door_why(), Some(app::door::DoorWhy::Refused(_))), "{:?}", shell.door_why());
    assert_eq!(std::fs::read(b.place()).expect("kept"), b"not a door", "what was there is left as it is");
    std::fs::remove_file(b.place()).expect("freed");
    shell.drain();
    assert!(shell.door.is_some() && shell.door_shut.is_none());
    assert_eq!(shell.door_why(), None, "open: nothing to say");
    let _ = apply(&mut shell, Action::Lock);
    std::fs::write(b.place(), b"not a door").expect("taken");
    answers!(app::action::apply_settled(&mut shell, Action::Unlock { pin: PIN.into() }), Applied::Unlocked);
    let _ = apply(&mut shell, Action::SetCliDesktop { on: false });
    shell.drain();
    assert_eq!(shell.door_why(), None, "not wanted: nothing to say");
    std::fs::remove_file(b.place()).expect("freed");
}

#[test]
fn each_flag_of_the_door_table_reaches_its_action() {
    if super::alone_in(module_path!(), "each_flag_of_the_door_table_reaches_its_action") {
        return;
    }
    let (b, mut shell) = Bench::new("table");
    let words = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let form = app::action::ImportForm::Words(words.to_string().into());
    let started = apply(&mut shell, Action::ImportIdentity { form, seat: app::roles::Role::Author, label: "imported".into(), network: app::deploy::UNDECIDED.into() });
    assert!(!matches!(started, Applied::Trouble(_)), "{started:?}");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while (shell.tasks.in_flight(app::task::Kind::Vault) || shell.tasks.in_flight(app::task::Kind::Seat)) && std::time::Instant::now() < until {
        shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    shell.drain();
    let id = shell.identities.as_ref().and_then(|r| r.rows.iter().find(|x| x.label == "imported").map(|x| x.id.clone())).expect("an identity");
    let _ = std::fs::create_dir_all(&b.root);
    let pass = b.root.join("pass");
    zikaron_glue::landing::land_bytes_for(zikaron_glue::landing::Readers::Owner, &pass, b"hunter2-passphrase\n").expect("owner-only");
    let secrets = ["mnemonic-file", "keystore-passphrase-file", "backup-password-file", "rest-key-file"];
    for (verb, flags) in app::door::verbs() {
        let flags: Vec<&str> = flags.into_iter().filter(|f| !(verb == "key-import" && *f == "mnemonic-file") && *f != "preset" && !(verb == "history" && matches!(*f, "dir" | "repo")) && !(verb == "held-import" && *f == "dir")).collect();
        let value = |f: &str| match f {
            "anchors" => format!(r#"[{{"chainId":1,"content":"v-{f}-1","payloadKind":"bare","tx":"v-{f}-1"}}]"#),
            "chain" | "to-chain" | "secs" | "bytes" | "cap" | "asks" => "4242".to_string(),
            "auto" | "open" | "state" | "exclusive" | "companion" | "estimate" | "scan" => "on".to_string(),
            "since" => "2026-01-01".to_string(),
            "until" => "2026-12-31".to_string(),
            "for-identity" => format!("0x{}", "Ab".repeat(20)),
            "on-conflict" => "aside".to_string(),
            "zone" => "utc".to_string(),
            "name" if verb == "network-choose" => app::deploy::CUSTOM.to_string(),
            "entry" if matches!(verb, "queue-entry" | "face-reseat") => format!("0x{}", "ab".repeat(32)),
            "tx" => format!("0x{}", "cd".repeat(32)),
            "endpoint" => "4242=http://v-endpoint-1".to_string(),
            "role" if verb != "face-key" => "grantee".to_string(),
            "id" => id.clone(),
            f if secrets.contains(&f) => pass.display().to_string(),
            _ => format!("v-{f}-1"),
        };
        let args: Vec<(String, String)> = flags.iter().map(|f| (f.to_string(), value(f))).collect();
        let q = Request { verb: verb.to_string(), home: String::new(), args };
        let act = match app::door::turn_of(&shell, &q).unwrap_or_else(|f| panic!("{verb}: {f:?}")) {
            app::door::Turn::Act(a) => a,
            app::door::Turn::Send { count } => Action::SendBatch { count },
            app::door::Turn::Await => Action::SendAsked { count: 0 },
            app::door::Turn::Follow => Action::SendBatch { count: 0 },
            app::door::Turn::Walk => Action::Upgrade,
        };
        assert_eq!(act.verb(), Some(verb), "{verb} becomes the action whose verb it is");
        let said = format!("{act:?}");
        assert!(!said.contains("hunter2"), "{verb}: a secret file's text is never in the action's words: {said}");
        for f in flags.iter().filter(|f| !secrets.contains(f) && !(verb == "key-list" && **f == "role") && !matches!(**f, "on-conflict" | "estimate")) {
            let marker = match *f {
                "chain" | "to-chain" | "secs" | "bytes" | "cap" | "asks" => "4242".to_string(),
                "auto" | "open" | "state" | "exclusive" | "companion" | "scan" => "true".to_string(),
                "since" => "2026-01-01".to_string(),
                "until" => "2026-12-31".to_string(),
                "for-identity" => format!("0x{}", "ab".repeat(20)),
                "zone" => "Utc".to_string(),
                "name" if verb == "network-choose" => app::deploy::CUSTOM.to_string(),
                "entry" if matches!(verb, "queue-entry" | "face-reseat") => format!("0x{}", "ab".repeat(32)),
                "tx" => format!("0x{}", "cd".repeat(32)),
                "role" if verb == "face-consent" => "grantee".to_string(),
                "role" if verb != "face-key" => "Grantee".to_string(),
                "id" => id.clone(),
                _ => format!("v-{f}-1"),
            };
            assert!(said.contains(&marker), "{verb} --{f} reaches the action: {said}");
        }
    }
    let empty = Request { verb: String::new(), home: String::new(), args: Vec::new() };
    let refused: Vec<&str> = app::door::verbs().into_iter().map(|(v, _)| v).filter(|v| app::door::turn_of(&shell, &Request { verb: v.to_string(), ..empty.clone() }).is_err()).collect();
    assert_eq!(
        refused,
        ["history", "auto-anchor", "audit-every", "zone-set", "proxy-set", "key-new", "key-import", "key-label", "identity-switch", "role-switch", "vault-backup-peek", "network-choose", "home-cap", "ledger-fetch", "adopt", "mirror-export", "home-change", "home-move", "queue-entry", "anchor-bump", "chain-remove", "chain-move", "chain-bridge", "rest-add", "rest-remove", "log-index-add", "log-index-remove", "rest-mode", "log-asks", "face-consent", "publish-set", "kit-link", "kit-drop", "repo-add", "held-import", "held-upstream", "held-note", "review-every", "book-read", "address-remember", "address-forget", "diligence", "face-reseat"],
        "a request missing a flag its action needs is refused at the row"
    );
    let named = |given: &str| app::door::turn_of(&shell, &Request { verb: "identity-switch".into(), home: String::new(), args: vec![("id".into(), given.into())] }).err().and_then(|f| f.which());
    assert_eq!(named("nobody-at-all"), Some(app::fault::Known::NoIdentity), "a name that matches no identity is refused by name");
}

#[test]
fn a_window_not_shown_answers_the_door_and_still_locks() {
    if super::alone_in(module_path!(), "a_window_not_shown_answers_the_door_and_still_locks") {
        return;
    }
    let (b, mut shell) = Bench::new("unseen");
    settle(&mut shell);
    shell.machine.auto_lock = true;
    shell.machine.auto_lock_secs = 900;
    let ctx = zikaron_ui::egui::Context::default();
    let mut w = app::window::UnseenProbe::new(shell);
    let ask = |w: &mut app::window::UnseenProbe, q: Request| -> Option<Reply> {
        let h = send(&b.place(), q.to_bytes());
        let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while !h.is_finished() && std::time::Instant::now() < until {
            w.pass(&ctx, 0.001);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        h.join().ok().flatten().and_then(|b| Reply::of_bytes(&b))
    };
    let file = b.root.join("work.txt");
    std::fs::write(&file, b"the work").expect("file");
    let wrote = ask(&mut w, b.ask("history", &[("file", &file.display().to_string()), ("note", "a work")]));
    let (seq, id) = head(w.shell());
    let ledger = w.shell().home.as_ref().unwrap().dir(app::home::Slot::Ledger).display().to_string();
    assert_eq!(wrote, Some(Reply::Wrote { entry_id: id, ledger, seq }), "a write through the door, the window not shown");
    let cleaned = ask(&mut w, b.ask("clean", &[]));
    assert!(matches!(cleaned, Some(Reply::Cleaned { done: false, .. })), "a clean-up list through the door, the window not shown: {cleaned:?}");
    assert!(w.shell().unlocked());
    w.pass(&ctx, 901.0);
    assert!(!w.shell().unlocked(), "the idle lock falls due in a pass the window does not draw");
}

#[test]
fn the_door_does_not_hold_off_idle_locking() {
    let window = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/window/mod.rs")).expect("window");
    let moves: Vec<&str> = window.lines().filter(|l| l.contains("last_input =")).collect();
    assert_eq!(moves.len(), 1, "{moves:?}");
    let at = window.find(moves[0]).expect("there");
    let before = &window[window[..at].rfind('\n').map(|i| window[..i].rfind('\n').unwrap_or(0)).unwrap_or(0)..at];
    assert!(before.contains("i.events.is_empty()"), "moved only by input events: {before}");
    let turn = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/turn.rs")).expect("source");
    assert!(!turn.contains("last_input ="), "the turn is told the idle moment and never moves it");
    for f in ["src/door.rs", "src/shell.rs"] {
        let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(f)).expect("source");
        assert!(!text.contains("last_input"), "{f} never moves the idle moment");
    }
}

#[cfg(unix)]
#[test]
fn the_command_line_switch_reads_and_refuses_through_the_action_layer() {
    if super::alone_in(module_path!(), "the_command_line_switch_reads_and_refuses_through_the_action_layer") {
        return;
    }
    let (b, mut shell) = Bench::new("clipath");
    let dir = b.root.join("bin");
    // SAFETY: this test runs alone in its own process.
    unsafe { std::env::set_var(zikaron_os::cli_path::ENV_DIR, &dir) };
    let beside = app::action::cli_beside().expect("beside this program");
    assert!(!beside.is_file(), "a test binary has no command line beside it");
    answers!(apply(&mut shell, Action::ReadCliPath), Applied::CliPathRead(zikaron_os::cli_path::State::Unsupported(_)));
    assert!(matches!(shell.cli_path, Some(zikaron_os::cli_path::State::Unsupported(_))), "the row reads the shell's reading");
    let first = apply(&mut shell, Action::SetCliPath { on: true });
    assert_eq!(first, Applied::Started(app::task::Kind::CliPath));
    let mut said = None;
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while said.is_none() && std::time::Instant::now() < until {
        said = shell.drain().into_iter().find(|o| o.kind == app::task::Kind::CliPath).map(|o| o.result.err().and_then(|f| f.which()));
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert_eq!(said, Some(Some(app::fault::Known::CliPathUnsupported)));
    assert!(!dir.exists(), "nothing made where the switch writes");
    unsafe { std::env::remove_var(zikaron_os::cli_path::ENV_DIR) };
}

#[test]
fn a_shell_let_go_of_closes_its_door() {
    if super::alone_in(module_path!(), "a_shell_let_go_of_closes_its_door") {
        return;
    }
    let (b, shell) = Bench::new("dropped");
    assert!(shell.door.is_some());
    drop(shell);
    assert_eq!(zikaron_os::door::connect(&b.place()).err().map(|e| e.kind()), Some(std::io::ErrorKind::NotFound), "let go: no door");
    let mut next = boot();
    let _ = apply(&mut next, Action::OpenHome { root: b.home.display().to_string() });
    next.drain();
    assert!(next.door.is_some(), "the next shell opens its own");
    let r = served(&mut next, send(&b.place(), b.ask("annotate", &[("note", "after")]).to_bytes()));
    assert!(matches!(r, Some(Reply::Wrote { .. })), "{r:?}");
}

#[test]
fn an_anchor_through_the_door_asks_each_node_what_the_command_line_asks() {
    use super::send_gates::{chain, first_param, hash_of, node, Reply as Says, PLENTY};
    if super::alone_in(module_path!(), "an_anchor_through_the_door_asks_each_node_what_the_command_line_asks") {
        return;
    }
    let (b, mut shell) = Bench::new("two-roads");
    let sent: std::sync::Arc<std::sync::Mutex<Option<String>>> = std::sync::Arc::default();
    let answering = |sent: std::sync::Arc<std::sync::Mutex<Option<String>>>| {
        move |m: &str, body: &str| match m {
            "eth_sendRawTransaction" => {
                let h = hash_of(&first_param(body));
                *sent.lock().expect("sent") = Some(h.clone());
                Says::Result(format!("\"{h}\""))
            }
            "eth_getTransactionReceipt" => match sent.lock().expect("sent").clone() {
                Some(h) => Says::Result(format!("{{\"blockHash\":\"0x{}\",\"blockNumber\":\"0x40\",\"logs\":[],\"status\":\"0x1\",\"transactionHash\":\"{h}\"}}", "aa".repeat(32))),
                None => Says::Result("null".into()),
            },
            _ => chain(m, body, PLENTY),
        }
    };
    let (one, two) = (node(answering(sent.clone())), node(answering(sent.clone())));
    let file = b.root.join("w.txt");
    std::fs::write(&file, b"w").expect("file");
    assert!(matches!(served(&mut shell, send(&b.place(), b.ask("history", &[("file", &file.display().to_string())]).to_bytes())), Some(Reply::Wrote { .. })));
    settle(&mut shell);
    super::write_on(&mut shell.settings, 31337, Some(app::key::Address([0x11; 20])));
    shell.send_backoff = Vec::new();
    shell.receipt_backoff = Vec::new();
    shell.endpoints = [&one, &two].iter().map(|n| app::chainx::Endpoint::at(31337, n.url.clone())).collect();
    answers!(apply(&mut shell, Action::SetCliAnchor { to: app::machine::CliAnchor::Send }), Applied::CliAnchorSet(_));
    let r = served(&mut shell, send(&b.place(), b.ask("anchor", &[]).to_bytes()));
    assert!(matches!(r, Some(Reply::Anchored { .. })), "anchored through the door: {r:?}");
    for (n, at) in [("one", &one), ("two", &two)] {
        let asked = at.methods();
        let upto = asked.iter().position(|m| m == "eth_getTransactionCount").map(|i| i + 1).unwrap_or(asked.len());
        let count = |m: &str| asked[..upto].iter().filter(|x| *x == m).count();
        println!("SAID door anchor {n}: {:?}", &asked[..upto]);
        assert_eq!(count("eth_chainId"), 1, "{n}: the chain id, once: {asked:?}");
        assert_eq!(count("eth_blockNumber"), 1, "{n}: the head, once: {asked:?}");
        assert_eq!(count("eth_getLogs"), 1, "{n}: the lineage's window, once: {asked:?}");
    }
}

#[test]
fn an_anchor_over_nodes_at_two_heads_asks_each_node_the_window_once() {
    use super::send_gates::{chain, first_param, hash_of, node, Reply as Says, PLENTY};
    if super::alone_in(module_path!(), "an_anchor_over_nodes_at_two_heads_asks_each_node_the_window_once") {
        return;
    }
    let (b, mut shell) = Bench::new("two-heads");
    let sent: std::sync::Arc<std::sync::Mutex<Option<String>>> = std::sync::Arc::default();
    let answering = |sent: std::sync::Arc<std::sync::Mutex<Option<String>>>, head: &'static str| {
        move |m: &str, body: &str| match m {
            "eth_blockNumber" => Says::Result(head.into()),
            "eth_sendRawTransaction" => {
                let h = hash_of(&first_param(body));
                *sent.lock().expect("sent") = Some(h.clone());
                Says::Result(format!("\"{h}\""))
            }
            "eth_getTransactionReceipt" => match sent.lock().expect("sent").clone() {
                Some(h) => Says::Result(format!("{{\"blockHash\":\"0x{}\",\"blockNumber\":\"0x40\",\"logs\":[],\"status\":\"0x1\",\"transactionHash\":\"{h}\"}}", "aa".repeat(32))),
                None => Says::Result("null".into()),
            },
            _ => chain(m, body, PLENTY),
        }
    };
    let (ahead, behind) = (node(answering(sent.clone(), "\"0x40\"")), node(answering(sent.clone(), "\"0x3f\"")));
    let file = b.root.join("w.txt");
    std::fs::write(&file, b"w").expect("file");
    assert!(matches!(served(&mut shell, send(&b.place(), b.ask("history", &[("file", &file.display().to_string())]).to_bytes())), Some(Reply::Wrote { .. })));
    settle(&mut shell);
    super::write_on(&mut shell.settings, 31337, Some(app::key::Address([0x11; 20])));
    shell.send_backoff = Vec::new();
    shell.receipt_backoff = Vec::new();
    shell.endpoints = [&ahead, &behind].iter().map(|n| app::chainx::Endpoint::at(31337, n.url.clone())).collect();
    answers!(apply(&mut shell, Action::SetCliAnchor { to: app::machine::CliAnchor::Send }), Applied::CliAnchorSet(_));
    let r = served(&mut shell, send(&b.place(), b.ask("anchor", &[]).to_bytes()));
    assert!(matches!(r, Some(Reply::Anchored { .. })), "anchored through the door: {r:?}");
    for (n, at) in [("ahead", &ahead), ("behind", &behind)] {
        let asked = at.methods();
        let upto = asked.iter().position(|m| m == "eth_getTransactionCount").map(|i| i + 1).unwrap_or(asked.len());
        let count = |m: &str| asked[..upto].iter().filter(|x| *x == m).count();
        assert_eq!(count("eth_getLogs"), 1, "{n}: the lineage's window, once: {asked:?}");
    }
}


fn slow_node() -> String {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for tcp in l.incoming().flatten() {
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(800));
                drop(tcp);
            });
        }
    });
    format!("http://127.0.0.1:{port}")
}

#[test]
fn a_review_asked_while_the_window_reviews_is_answered_by_that_review() {
    if super::alone_in(module_path!(), "a_review_asked_while_the_window_reviews_is_answered_by_that_review") {
        return;
    }
    let (b, mut shell) = Bench::new("review-joins");
    shell.commit_settings(|s| s.put_write(31337, app::key::Address([0x11; 20]), 0, Vec::new())).expect("a chain");
    let node = slow_node();
    let set = served(&mut shell, send(&b.place(), b.ask("endpoints-set", &[("endpoint", &format!("31337={node}"))]).to_bytes()));
    assert!(!matches!(set, Some(Reply::Refused { .. }) | None), "{set:?}");
    settle(&mut shell);
    let kind = app::task::Kind::Review;
    answers!(apply(&mut shell, Action::ReviewVault), Applied::Started(app::task::Kind::Review));
    let window = shell.tasks.starts(kind);
    assert!(shell.tasks.in_flight(kind), "the window's own review is under way");
    let r = served(&mut shell, send(&b.place(), b.ask("held-review", &[]).to_bytes()));
    assert!(r.is_some() && !matches!(r, Some(Reply::Refused { .. })), "joined, not refused: {r:?}");
    assert_eq!(shell.tasks.starts(kind), window, "answered by the review already under way, none started again");
    settle(&mut shell);
    answers!(apply(&mut shell, Action::ReviewVault), Applied::Started(app::task::Kind::Review));
    let before = shell.tasks.starts(kind);
    shell.vault_changed = true;
    let r = served(&mut shell, send(&b.place(), b.ask("held-review", &[]).to_bytes()));
    assert!(r.is_some() && !matches!(r, Some(Reply::Refused { .. })), "waited and answered, not refused: {r:?}");
    assert_eq!(shell.tasks.starts(kind), before + 1, "the vault changed under it: one review of its own after that one landed");
    settle(&mut shell);
    match app::door::refused(&app::fault::Fault::known(app::fault::Known::InFlight, "anchor")) {
        Reply::Refused { next: Some((zh, en)), .. } => assert!(zh.starts_with('请') && !en.is_empty(), "{zh} / {en}"),
        other => panic!("a refusal on the door carries what to do next: {other:?}"),
    }
}

#[test]
fn a_copy_not_in_the_list_is_named_as_not_in_the_list_with_what_to_do() {
    if super::alone_in(module_path!(), "a_copy_not_in_the_list_is_named_as_not_in_the_list_with_what_to_do") {
        return;
    }
    let (b, mut shell) = Bench::new("kit-drop-absent");
    let gone = b.root.join("kit-0dac9ae7.zkit").display().to_string();
    match served(&mut shell, send(&b.place(), b.ask("kit-drop", &[("copy", &gone)]).to_bytes())) {
        Some(Reply::Refused { code, next: Some((zh, en)), .. }) => {
            assert_eq!(zikaron_cli::codes_own::desk_reason(&code).map(|(r, _)| r.as_str()), Some("E_NOT_IN_LIST"), "a copy this machine does not list; victim: one told the entry a note points to is missing");
            assert!(zh.starts_with('请') && !en.is_empty(), "what to do next: {zh}");
        }
        other => panic!("{other:?}"),
    }
}

fn listed_kit(b: &Bench, shell: &Shell, name: &str, extra: Option<&str>) -> (PathBuf, PathBuf) {
    let home = shell.home.as_ref().expect("a home");
    let pile = home.ledger().expect("a ledger").pile().expect("its entries").items;
    let out = b.root.join(name);
    let bundle = zikaron_glue::pack::Bundle { root: app::auditx::root_of(&pile).ok(), entries: pile, note: "n".into(), ..Default::default() };
    let landed = zikaron_glue::pack::export_as(&out, bundle, zikaron_glue::pack::Form::File).expect("a package");
    let facts = app::kitsindex::facts_of(&out).expect("its facts");
    app::kitsindex::add(&app::home::machine_dir().expect("machine"), home, &out, &landed.kit_id, 1, None, facts).expect("listed on this machine");
    let proofs = zikaron_glue::anchorproofs::beside(&out);
    std::fs::create_dir_all(&proofs).expect("the proofs folder");
    std::fs::write(proofs.join(zikaron_glue::anchorproofs::file_of(&[0x5a; 32])), b"{}").expect("a proof");
    if let Some(other) = extra {
        std::fs::write(proofs.join(other), b"mine").expect("a file of the user's");
    }
    (out, proofs)
}

#[test]
fn a_copy_dropped_takes_its_proofs_folder_and_keeps_one_holding_anything_else() {
    if super::alone_in(module_path!(), "a_copy_dropped_takes_its_proofs_folder_and_keeps_one_holding_anything_else") {
        return;
    }
    let (b, mut shell) = Bench::new("drop-proofs");
    let (out, proofs) = listed_kit(&b, &shell, "kit-a.zkit", None);
    match apply(&mut shell, Action::DropKitCopy { path: out.display().to_string() }) {
        Applied::KitDropped { dir_removed: true, kept, .. } => assert!(kept.is_empty(), "{kept:?}"),
        other => panic!("{other:?}"),
    }
    assert!(!out.exists() && !proofs.exists(), "the copy and the proofs folder beside it are gone; victim: one who drops a copy to clear this machine and leaves its anchor proofs behind");
    let (out, proofs) = listed_kit(&b, &shell, "kit-b.zkit", Some("我的笔记.txt"));
    let r = served(&mut shell, send(&b.place(), b.ask("kit-drop", &[("copy", &out.display().to_string())]).to_bytes()));
    let answer = match r {
        Some(Reply::Done { answer }) => answer,
        other => panic!("{other:?}"),
    };
    assert!(!out.exists() && proofs.join("我的笔记.txt").exists(), "a folder holding another file is left, with that file: {answer}");
    assert!(answer.contains("\"kept\"") && answer.contains("\"why\":\"foreign\"") && answer.contains("\"kind\":\"proofs\""), "and named in the answer: {answer}");
}

#[test]
fn a_clean_up_takes_a_package_once_however_many_lists_hold_it_and_each_of_two_apart() {
    if super::alone_in(module_path!(), "a_clean_up_takes_a_package_once_however_many_lists_hold_it_and_each_of_two_apart") {
        return;
    }
    let (b, shell) = Bench::new("clean-once");
    let machine = app::home::machine_dir().expect("machine");
    let kinds = |p: &app::exports::Plan| (p.remove.iter().map(|i| (i.kind.word(), i.path.clone())).collect::<Vec<_>>(), p.keep.len());
    let at = |p: &std::path::Path| p.display().to_string();
    let (window, window_proofs) = listed_kit(&b, &shell, "window.zkit", None);
    assert_eq!(kinds(&app::exports::plan(&machine).expect("a plan")), (vec![("kit", at(&window)), ("proofs", at(&window_proofs))], 0), "a package only the window listed, as before");
    let (both, both_proofs) = listed_kit(&b, &shell, "both.zkit", None);
    app::exports::record_plain(&both, app::exports::Kind::Kit).expect("on the exports list too");
    let mirror = b.root.join("plain-mirror");
    std::fs::create_dir_all(&mirror).expect("a folder");
    std::fs::write(mirror.join("a.txt"), b"a").expect("its file");
    app::exports::record_plain(&mirror, app::exports::Kind::Mirror).expect("only on the exports list");
    let each = vec![("kit", at(&window)), ("proofs", at(&window_proofs)), ("kit", at(&both)), ("proofs", at(&both_proofs)), ("mirror", at(&mirror))];
    assert_eq!(kinds(&app::exports::plan(&machine).expect("a plan")), (each.clone(), 0), "one item a path");
    assert_eq!(kinds(&app::exports::clean(&machine).expect("cleaned")), (each, 0), "removed once, nothing said as left");
    assert!(!window.exists() && !both.exists() && !mirror.exists(), "gone");
    assert_eq!(kinds(&app::exports::plan(&machine).expect("a plan")), (vec![], 0), "and on neither list");
}

#[test]
fn with_the_links_unread_nothing_is_cleaned_or_dropped() {
    if super::alone_in(module_path!(), "with_the_links_unread_nothing_is_cleaned_or_dropped") {
        return;
    }
    let (b, mut shell) = Bench::new("clean-links");
    let machine = app::home::machine_dir().expect("machine");
    let (out, proofs) = listed_kit(&b, &shell, "kit.zkit", None);
    let links = machine.join(app::kitsindex::DIR).join(app::kitsindex::OVERRIDES);
    std::fs::write(&links, b"not a sealed file").expect("the links made unreadable");
    let index = std::fs::read(app::kitsindex::path_in(&machine)).expect("the index");
    let got = app::exports::clean(&machine);
    assert!(got.is_err(), "refused by name: {got:?}");
    assert!(out.exists() && proofs.exists(), "victim: one told the clean-up failed whose packages are already gone");
    assert_eq!(std::fs::read(app::kitsindex::path_in(&machine)).expect("the index"), index, "the index as it was");
    let got = apply(&mut shell, Action::DropKitCopy { path: out.display().to_string() });
    assert!(matches!(got, Applied::Trouble(_)), "{got:?}");
    assert!(out.exists() && proofs.exists(), "a copy dropped alike: refused, nothing gone");
    std::fs::remove_file(&links).expect("the links put right");
    let done = app::exports::clean(&machine).expect("cleaned");
    assert!(done.remove.len() == 2 && !out.exists() && !proofs.exists(), "readable again: cleaned");
}

fn listed_noted(shell: &Shell, out: &Path, note: &str) -> app::kitsindex::Row {
    let home = shell.home.as_ref().expect("a home");
    let pile = home.ledger().expect("a ledger").pile().expect("its entries").items;
    let bundle = zikaron_glue::pack::Bundle { root: app::auditx::root_of(&pile).ok(), entries: pile, note: note.into(), ..Default::default() };
    let landed = zikaron_glue::pack::export_as(out, bundle, zikaron_glue::pack::Form::File).expect("a package");
    let facts = app::kitsindex::facts_of(out).expect("its facts");
    app::kitsindex::add(&app::home::machine_dir().expect("machine"), home, out, &landed.kit_id, 1, None, facts).expect("listed on this machine")
}

fn link_of(out: &Path) -> Option<String> {
    let rows = app::kitsindex::read(&app::home::machine_dir().expect("machine")).expect("the index").unwrap_or_default();
    rows.into_iter().find(|r| Path::new(&r.path) == out).unwrap_or_else(|| panic!("{} is listed", out.display())).link
}

fn links_kept() -> String {
    let at = app::home::machine_dir().expect("machine").join(app::kitsindex::DIR).join(app::kitsindex::OVERRIDES);
    String::from_utf8(app::local::read(&at, app::local::Doc::KitLinks).expect("the links").unwrap_or_default()).expect("text")
}

#[test]
fn a_link_set_by_hand_is_that_packages_and_not_the_next_ones_at_its_path() {
    if super::alone_in(module_path!(), "a_link_set_by_hand_is_that_packages_and_not_the_next_ones_at_its_path") {
        return;
    }
    let (b, mut shell) = Bench::new("hand-link");
    let machine = app::home::machine_dir().expect("machine");
    let at = |name: &str| b.root.join(name);
    let away = |out: &Path, to: &str| std::fs::rename(out, at(to)).expect("moved away by hand");
    let set = |shell: &mut Shell, out: &Path, link: &str| assert!(matches!(apply(shell, Action::SetKitLink { path: out.display().to_string(), link: link.into() }), Applied::KitLinked { .. }));
    let hand = |s: &str| Some(format!("https://hand.example/{s}/"));

    let out = at("a.zkit");
    let first = listed_noted(&shell, &out, "the first");
    set(&mut shell, &out, "https://hand.example/a/");
    assert_eq!(link_of(&out), hand("a"));
    away(&out, "a-moved.zkit");
    let second = listed_noted(&shell, &out, "another");
    assert_ne!(first.id, second.id);
    assert_eq!((second.link, link_of(&out)), (None, None), "victim: one who follows the new row's link and fetches the old package");
    assert!(!links_kept().contains("hand.example/a/"), "the old one's link is void with it: {}", links_kept());
    let r = served(&mut shell, send(&b.place(), b.ask("kit-link", &[("copy", &out.display().to_string()), ("url", "https://hand.example/a2/")]).to_bytes()));
    assert!(matches!(r, Some(Reply::Done { .. })), "set by the command line");
    away(&out, "a2-moved.zkit");
    assert_eq!(listed_noted(&shell, &out, "a third").link, None, "one set by the command line, judged alike");

    let same = at("same.zkit");
    listed_noted(&shell, &same, "kept");
    set(&mut shell, &same, "https://hand.example/same/");
    let set_publish = app::action::apply_settled(&mut shell, Action::SetPublish { url: "https://records.example/kits/".into() });
    assert_eq!(shell.settings.publish.as_deref(), Some("https://records.example/kits/"), "{set_publish:?}");
    assert_eq!(link_of(&same), hand("same"), "the publish address changed: the link set by hand stays; victim: one whose link is taken by a setting");
    away(&same, "same-moved.zkit");
    assert_eq!(listed_noted(&shell, &same, "kept").link, hand("same"), "the same package written there again keeps its link");

    let (left, right) = (at("left.zkit"), at("right.zkit"));
    for (out, s) in [(&left, "left"), (&right, "right")] {
        listed_noted(&shell, out, s);
        set(&mut shell, out, &format!("https://hand.example/{s}/"));
    }
    assert!(matches!(apply(&mut shell, Action::DropKitCopy { path: left.display().to_string() }), Applied::KitDropped { .. }));
    assert_eq!(link_of(&right), hand("right"), "one dropped, the other's link stays");
    app::exports::clean(&machine).expect("cleaned");
    assert_eq!(listed_noted(&shell, &right, "right").link, None, "cleaned with its package, not back with the next");
}

#[test]
fn a_link_kept_with_no_package_named_is_taken_only_for_the_one_listed_there_and_stays_readable_to_the_version_before() {
    if super::alone_in(module_path!(), "a_link_kept_with_no_package_named_is_taken_only_for_the_one_listed_there_and_stays_readable_to_the_version_before") {
        return;
    }
    let (b, mut shell) = Bench::new("hand-link-old");
    use zikaron::json::Value;
    let room = app::home::machine_dir().expect("machine").join(app::kitsindex::DIR);
    let before = |out: &Path| {
        let plain = zikaron::json::canon_bytes(&Value::Obj(vec![(out.display().to_string(), Value::Str("https://hand.example/old/".into()))]));
        app::local::put(&room, app::kitsindex::OVERRIDES, app::local::Doc::KitLinks, &plain).expect("as the version before kept it");
    };
    let out = b.root.join("old.zkit");
    listed_noted(&shell, &out, "one");
    before(&out);
    std::fs::remove_file(&out).expect("moved");
    assert_eq!(listed_noted(&shell, &out, "one").link.as_deref(), Some("https://hand.example/old/"), "the one listed there written again: its link stays");
    before(&out);
    std::fs::remove_file(&out).expect("moved");
    assert_eq!(listed_noted(&shell, &out, "two").link, None, "another written there: not taken; victim: one who updates and follows the new row to the old package");
    before(&out);
    std::fs::remove_file(&out).expect("moved");
    std::fs::write(app::kitsindex::path_in(&app::home::machine_dir().expect("machine")), app::kitsindex::bytes_of(&[])).expect("the index lost");
    assert_eq!(listed_noted(&shell, &out, "three").link, None, "nothing listed there to tell whose it was: not taken");
    assert!(matches!(apply(&mut shell, Action::SetKitLink { path: out.display().to_string(), link: "https://hand.example/new/".into() }), Applied::KitLinked { .. }));
    let Ok(Value::Obj(kept)) = zikaron::json::parse(links_kept().as_bytes()) else { panic!("{}", links_kept()) };
    assert!(kept.iter().all(|(_, v)| v.as_str().is_some()), "every value is text, as the version before reads them; victim: one who goes back a version and can neither export nor clean");
    assert!(kept.iter().any(|(k, v)| *k == out.display().to_string() && v.as_str() == Some("https://hand.example/new/")), "the path and its link as before: {}", links_kept());
}
