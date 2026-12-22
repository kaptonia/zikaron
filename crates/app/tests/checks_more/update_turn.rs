use app::action::{apply, Action, Applied};
use app::task::Kind;
use app::update::{self as u, Checked, Landed, Phase, Release, Say};
use app::window::{NoticeFrame, NoticeStep};

fn booted() -> app::shell::Shell {
    super::vault_open();
    zikaron_net::set_choice(zikaron_net::Choice::Off);
    let ctx = zikaron_ui::egui::Context::default();
    app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx))
}

fn closed_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").expect("bind").local_addr().expect("addr").port()
}

struct Stall {
    port: u16,
    held: std::sync::Arc<std::sync::Mutex<Vec<std::net::TcpStream>>>,
    came: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    holding: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Stall {
    fn start() -> Stall {
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = l.local_addr().expect("addr").port();
        let held = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let came = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let holding = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        let (h, c, on) = (held.clone(), came.clone(), holding.clone());
        std::thread::spawn(move || {
            for s in l.incoming().flatten() {
                if on.load(std::sync::atomic::Ordering::SeqCst) {
                    h.lock().unwrap_or_else(|e| e.into_inner()).push(s);
                } else {
                    let _ = s.shutdown(std::net::Shutdown::Both);
                }
                c.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
        });
        Stall { port, held, came, holding }
    }

    fn hold(&self) {
        self.holding.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    fn reached(&self, before: usize) {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while self.came.load(std::sync::atomic::Ordering::SeqCst) <= before {
            assert!(std::time::Instant::now() < until, "the check reaches the stalling end");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    fn count(&self) -> usize {
        self.came.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn release(&self) {
        self.holding.store(false, std::sync::atomic::Ordering::SeqCst);
        for s in self.held.lock().unwrap_or_else(|e| e.into_inner()).drain(..) {
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
    }
}

fn source_at(port: u16) -> u::Source {
    u::Source { base: format!("https://127.0.0.1:{port}"), repo: "owner/repo".into(), root: String::new(), chain: 0, registry: String::new(), nodes: Vec::new() }
}

fn landed(shell: &mut app::shell::Shell, kind: Kind) -> Option<Landed> {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let mut got = None;
    while std::time::Instant::now() < until {
        for o in shell.drain() {
            if o.kind == kind {
                if let Ok(app::task::Done::Updated(l)) = o.result {
                    got = Some(*l);
                }
            }
        }
        if !shell.tasks.in_flight(kind) {
            return got;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    got
}

fn unreached_why(l: Option<Landed>) -> Option<String> {
    match l {
        Some(Landed::Checked { got: Checked::Unreached(why), .. }) => Some(why),
        Some(Landed::Fetched { got: u::Fetched::Unreached(why), .. }) => Some(why),
        _ => None,
    }
}

fn rel(port: u16, v: u::Version) -> Release {
    let a = |n: &str| u::Asset { name: n.into(), url: format!("https://127.0.0.1:{port}/a/{n}"), size: 1 };
    Release { version: v, published: "2026-12-20".into(), package: a("p.dmg"), sums: a(u::SUMS), kit: Some(a("k.zkit")) }
}

#[test]
fn a_check_after_a_cancel_goes_out_as_usual() {
    if super::alone_in(module_path!(), "a_check_after_a_cancel_goes_out_as_usual") {
        return;
    }
    let mut shell = booted();
    let port = closed_port();
    u::set_source(Some(source_at(port)));
    let at = format!("127.0.0.1:{port}");
    for round in 0..2 {
        assert_eq!(apply(&mut shell, Action::CancelUpdate), Applied::Update(u::Did::Cancelled));
        assert_eq!(apply(&mut shell, Action::CheckUpdate), Applied::Started(Kind::UpdateCheck), "{round}");
        let why = unreached_why(landed(&mut shell, Kind::UpdateCheck)).expect("the check lands");
        assert!(why.contains(&at), "{round}: the check after a cancel went out to the release page, not stopped before it began: {why:?}");
        assert_eq!(shell.update.phase, Phase::Unreached);
    }
    shell.update.phase = Phase::Found(rel(port, (0, 2, 9, 0)));
    assert_eq!(apply(&mut shell, Action::CancelUpdate), Applied::Update(u::Did::Cancelled));
    assert_eq!(apply(&mut shell, Action::FetchUpdate), Applied::Started(Kind::UpdateFetch));
    let why = unreached_why(landed(&mut shell, Kind::UpdateFetch)).expect("the download lands");
    assert!(why.contains(&at), "a download after a cancel goes out as usual: {why:?}");
    let stall = Stall::start();
    u::set_source(Some(source_at(stall.port)));
    shell.update.phase = Phase::Unknown;
    let before = stall.count();
    assert_eq!(apply(&mut shell, Action::CheckUpdate), Applied::Started(Kind::UpdateCheck));
    let running = shell.update.stop.clone();
    stall.reached(before);
    assert_eq!(apply(&mut shell, Action::CheckUpdate), Applied::Refused(Kind::UpdateCheck), "a second check while one runs is refused");
    assert!(std::sync::Arc::ptr_eq(&running, &shell.update.stop), "the refused check left the running check's flag in place");
    assert_eq!(apply(&mut shell, Action::CancelUpdate), Applied::Update(u::Did::Cancelled));
    assert!(running.load(std::sync::atomic::Ordering::SeqCst), "the cancel raised the flag the running check holds");
    let began = std::time::Instant::now();
    stall.release();
    assert!(landed(&mut shell, Kind::UpdateCheck).is_some(), "the check lands");
    assert!(began.elapsed() < std::time::Duration::from_secs(5));
    u::set_source(None);
}

#[test]
fn a_check_in_flight_keeps_the_row_and_its_keys_wait() {
    if super::alone_in(module_path!(), "a_check_in_flight_keeps_the_row_and_its_keys_wait") {
        return;
    }
    let mut shell = booted();
    let stall_end = Stall::start();
    let stall = stall_end.port;
    u::set_source(Some(source_at(stall)));
    let dir = std::env::temp_dir().join(format!("zk-update-turn-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let ready = u::Ready { version: (0, 2, 9, 0), path: dir.join("p.dmg"), digest: "0x00".into(), block: 3 };
    let forms = [
        ("unknown", Phase::Unknown, "Check"),
        ("current", Phase::Current, "Check"),
        ("unreached", Phase::Unreached, "Check"),
        ("found", Phase::Found(rel(stall, (0, 2, 9, 0))), "Fetch"),
        ("failed", Phase::Failed { release: rel(stall, (0, 2, 9, 0)), sums: true }, "Fetch"),
        ("unverified", Phase::Unverified(rel(stall, (0, 2, 9, 0))), "Fetch"),
        ("ready", Phase::Ready(ready), "Open"),
    ];
    for (name, phase, press) in forms {
        shell.update.phase = phase;
        let (s, before) = app::window::probe_update_row(shell);
        shell = s;
        let key = before.key.clone().expect("the row has its key");
        assert_eq!((key.press.as_str(), key.enabled, key.busy), (press, true, false), "{name}: before the check");
        stall_end.hold();
        let before_check = stall_end.count();
        assert_eq!(apply(&mut shell, Action::CheckUpdate), Applied::Started(Kind::UpdateCheck), "{name}");
        stall_end.reached(before_check);
        let (s, during) = app::window::probe_update_row(shell);
        shell = s;
        assert_eq!(during.line, before.line, "{name}: the row keeps the form it had before the check");
        let k = during.key.expect("the key stays where it was");
        assert_eq!((k.word.as_str(), k.press.as_str()), (key.word.as_str(), press), "{name}");
        let want = match press {
            "Check" => (false, true),
            "Fetch" => (false, false),
            _ => (true, false),
        };
        assert_eq!((k.enabled, k.busy), want, "{name}: checking, a check or download key cannot be pressed and the check key shows it is busy");
        assert_eq!(apply(&mut shell, Action::CancelUpdate), Applied::Update(u::Did::Cancelled));
        stall_end.release();
        let _ = landed(&mut shell, Kind::UpdateCheck);
        let (s, after) = app::window::probe_update_row(shell);
        shell = s;
        let k = after.key.expect("a key after the check");
        assert_eq!((k.enabled, k.busy), (true, false), "{name}: landed, the key is plain again");
    }
    u::set_source(None);
}

fn notice(shell: app::shell::Shell, steps: Vec<NoticeStep>) -> (app::shell::Shell, Vec<NoticeFrame>) {
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let got = app::window::probe_update_notice(&ctx, shell, steps, 1180.0, 800.0);
    app::lang::set(app::lang::Lang::Zh);
    got
}

#[test]
fn a_staying_update_notice_follows_a_change_of_language() {
    if super::alone_in(module_path!(), "a_staying_update_notice_follows_a_change_of_language") {
        return;
    }
    use app::lang::{fill2, Key, Lang};
    let words = |l: Lang, k: Key, v: &str, key: Key| {
        app::lang::set(l);
        let w = (fill2(k, app::lang::t(Key::AppName), v), app::lang::t(key).to_string());
        app::lang::set(Lang::Zh);
        w
    };
    let shell = booted();
    app::lang::set(Lang::Zh);
    let (zh, zh_key) = words(Lang::Zh, Key::UpdateToastCan, "0.2.9", Key::UpdateFetchGo);
    let (en, en_key) = words(Lang::En, Key::UpdateToastCan, "0.2.9", Key::UpdateFetchGo);
    let (shell, seen) = notice(shell, vec![NoticeStep::Say(Say::CanUpdate((0, 2, 9, 0))), NoticeStep::Lang(Lang::En), NoticeStep::Lang(Lang::Zh)]);
    assert_eq!(seen[0], NoticeFrame { showing: Some(zh.clone()), keys: vec![zh_key.clone()], waiting: 0 });
    assert_eq!(seen[1], NoticeFrame { showing: Some(en.clone()), keys: vec![en_key.clone()], waiting: 0 }, "the notice and its key in the language switched to");
    assert_eq!(seen[2], NoticeFrame { showing: Some(zh.clone()), keys: vec![zh_key.clone()], waiting: 0 }, "and back");

    let (ready_en, install_en) = words(Lang::En, Key::UpdateToastReady, "0.2.9", Key::UpdateInstall);
    let (shell, seen) = notice(shell, vec![NoticeStep::Say(Say::Ready((0, 2, 9, 0))), NoticeStep::Wait(0.5), NoticeStep::Other("另一条提示".into()), NoticeStep::Lang(Lang::En), NoticeStep::Wait(5.0)]);
    assert_eq!((seen[2].showing.as_deref(), seen[2].waiting), (Some("另一条提示"), 1), "the staying notice waits behind another said later");
    assert_eq!(seen[4], NoticeFrame { showing: Some(ready_en), keys: vec![install_en], waiting: 0 }, "the waiting notice changed with the language too");

    let (shell, seen) = notice(shell, vec![NoticeStep::Say(Say::CanUpdate((0, 2, 9, 0))), NoticeStep::Away, NoticeStep::Lang(Lang::En), NoticeStep::Lang(Lang::Zh)]);
    assert_eq!(seen[0].showing, Some(zh), "said");
    assert!(seen[1..].iter().all(|f| f.showing.is_none() && f.waiting == 0), "closed or used, a change of language does not say it again: {seen:?}");

    let (_, seen) = notice(shell, vec![NoticeStep::Lang(Lang::En), NoticeStep::Lang(Lang::Zh)]);
    assert!(seen.iter().all(|f| f.showing.is_none() && f.waiting == 0), "with no notice, a change of language says nothing");
}

#[test]
fn the_first_opening_of_a_small_version_writes_the_switch_on_and_a_choice_is_never_undone() {
    if super::alone_in(module_path!(), "the_first_opening_of_a_small_version_writes_the_switch_on_and_a_choice_is_never_undone") {
        return;
    }
    let (release, small) = ((0, 2, 9, 0), (0, 2, 9, 1));
    let stored = || app::machine::read().expect("the machine's settings").update_small;
    let open = |v: u::Version, window: bool| {
        u::set_here(Some(v));
        let mut shell = booted();
        shell.update.auto = window;
        let before = shell.machine.takes_small();
        shell.keep_small_line();
        (before, shell)
    };
    let (on, _) = open(release, true);
    assert_eq!((on, stored()), (false, None), "a release: off, and nothing written");
    let (on, _) = open(small, false);
    assert_eq!((on, stored()), (true, None), "no window opened: nothing written");
    let (on, shell) = open(small, true);
    assert_eq!((on, stored(), shell.machine.update_small), (true, Some(true), Some(true)), "a small version's first opening");
    let (on, mut shell) = open(release, true);
    assert_eq!((on, stored()), (true, Some(true)), "the release after it still takes small versions");
    assert_eq!(apply(&mut shell, Action::SetUpdateSmall { on: false }), Applied::Update(u::Did::SmallSet(false)));
    assert_eq!((shell.machine.takes_small(), stored()), (false, Some(false)));
    let (on, _) = open(small, true);
    assert_eq!((on, stored()), (false, Some(false)), "turned off, a small version does not turn it on again");
    u::set_here(None);
}

#[test]
fn turning_the_switch_off_takes_a_small_versions_notice_away_and_leaves_a_releases() {
    if super::alone_in(module_path!(), "turning_the_switch_off_takes_a_small_versions_notice_away_and_leaves_a_releases") {
        return;
    }
    let (shell, seen) = notice(booted(), vec![NoticeStep::Say(Say::CanUpdate((0, 2, 9, 1))), NoticeStep::Relined(false), NoticeStep::Wait(1.0)]);
    assert!(seen[0].showing.as_deref().is_some_and(|s| s.contains("0.2.9.1")), "{seen:?}");
    assert_eq!(seen[2].showing, None, "the small version's notice goes with the switch");
    let (_, seen) = notice(shell, vec![NoticeStep::Say(Say::CanUpdate((0, 2, 9, 0))), NoticeStep::Relined(false), NoticeStep::Wait(1.0)]);
    assert!(seen[2].showing.as_deref().is_some_and(|s| s.contains("0.2.9")), "a release's stays: {seen:?}");
}
