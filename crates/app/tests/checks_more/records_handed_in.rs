use super::{seated, vault_open};
use app::action::{apply, apply_settled, Action, Applied};
use app::fault::Known;
use app::lang::{t, Key};
use app::task::Kind;
use std::path::{Path, PathBuf};

fn base(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("zk-records-handed-in-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("a scratch folder");
    d
}

fn put(p: &Path, bytes: &[u8]) -> PathBuf {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).expect("a folder");
    }
    std::fs::write(p, bytes).expect("a file");
    p.to_path_buf()
}

fn author(at: &Path) -> app::shell::Shell {
    vault_open();
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    seated(&mut shell, &at.join("author"));
    assert!(matches!(apply(&mut shell, Action::OpenHome { root: at.join("author").display().to_string() }), Applied::Homed { .. }));
    let _ = apply_settled(&mut shell, Action::Genesis { statement: "a ledger".into() });
    shell
}

fn repo(at: &Path) -> PathBuf {
    std::fs::create_dir_all(at).expect("a folder");
    let config = at.with_extension("gitconfig");
    std::fs::write(&config, b"").expect("an empty config");
    let git = |args: &[&str]| {
        let o = std::process::Command::new("git")
            .args(args)
            .current_dir(at)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", &config)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "")
            .output()
            .expect("git runs");
        assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
    };
    put(&at.join("f.txt"), b"in the repository");
    git(&["init", "-q", "."]);
    git(&["add", "f.txt"]);
    git(&["commit", "-q", "-m", "one"]);
    at.to_path_buf()
}

#[test]
fn only_what_is_handed_in_as_a_record_counts_as_one() {
    let at = base("shapes");
    let is = |p: &Path| zikaron_glue::recordcheck::is_record_at(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let kit = at.join("kit");
    put(&kit.join(zikaron_glue::names::MANIFEST), b"{}");
    assert!(is(&kit), "a kit folder: its manifest");
    let ledger = at.join("ledger");
    put(&ledger.join("seg").join(format!("{}.entry", "ab".repeat(32))), b"not even an entry");
    assert!(is(&ledger), "a ledger folder: an entry-named file however deep, however broken");
    let plain = at.join("plain");
    put(&plain.join("a.txt"), b"a");
    put(&plain.join("b").join("c.entry"), b"named short");
    assert!(!is(&plain), "a folder with no manifest and no entry-named file");
    std::fs::create_dir_all(at.join("empty")).expect("a folder");
    assert!(!is(&at.join("empty")), "an empty folder");
    let file = |name: &str, bytes: &[u8]| put(&at.join(name), bytes);
    let mut one_file = zikaron_glue::container::MAGIC.as_bytes().to_vec();
    one_file.extend(b"\nrest");
    assert!(is(&file("one.zkit", &one_file)), "a kit or grant in one file");
    let mut addressed = zikaron_glue::addressed::MAGIC.to_vec();
    addressed.extend(b"rest");
    assert!(is(&file("sealed.zkit", &addressed)), "a package sealed to a recipient");
    let mut local = zikaron_glue::sealed::MAGIC_V2.to_vec();
    local.extend(b"rest");
    assert!(is(&file("local.entry", &local)), "an entry sealed on this machine");
    for (name, bytes) in [
        ("canonical.json", &b"{\"author\":\"0x01\",\"body\":{}}"[..]),
        ("spaced.json", &b" \n\t{\r\n  \"author\" : 1"[..]),
        ("cut.json", &b"{\"author\":\"0x"[..]),
    ] {
        assert!(is(&file(name, bytes)), "{name}: an entry, whole or not, laid out or not");
    }
    for (name, bytes) in [
        ("hello.png", &[0x89u8, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a][..]),
        ("note.txt", &b"hello"[..]),
        ("array.json", &b"[1,2]"[..]),
        ("other.json", &b"{\"at\":1}"[..]),
        ("cased.json", &b"{\"Author\":1}"[..]),
        ("open.json", &b"{"[..]),
        ("empty.bin", &b""[..]),
        ("blank.txt", &b" \n\t "[..]),
    ] {
        assert!(!is(&file(name, bytes)), "{name}: not a record");
    }
    assert_eq!(zikaron_glue::recordcheck::is_record_at(&at.join("gone")).map_err(|e| e.kind()), Err(std::io::ErrorKind::NotFound), "a path not there is a read error, not \"not a record\"");
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let link = |name: &str, to: &Path| {
            let l = at.join(name);
            symlink(to, &l).expect("a link");
            l
        };
        for (name, to) in [("latest-kit", kit.clone()), ("latest-one", at.join("one.zkit")), ("latest-sealed", at.join("sealed.zkit")), ("latest-local", at.join("local.entry")), ("latest-ledger", ledger.clone()), ("latest-entry", at.join("canonical.json"))] {
            assert!(is(&link(name, &to)), "{name}: a link is judged by what it points to");
        }
        assert!(!is(&link("latest-note", &at.join("note.txt"))), "a link to an original is still no record");
        assert!(!is(&link("latest-plain", &plain)), "a link to a plain folder is still no record");
        assert_eq!(zikaron_glue::recordcheck::is_record_at(&link("dangling", &at.join("nowhere"))).map_err(|e| e.kind()), Err(std::io::ErrorKind::NotFound), "a link to nothing is a read error");
        let deep = at.join("ledger-linked");
        std::fs::create_dir_all(&deep).expect("a folder");
        symlink(ledger.join("seg"), deep.join("seg")).expect("a link inside");
        assert!(!is(&deep), "inside a folder a link is not followed, as the ledger folder reader does not follow it");
    }
}

#[test]
fn an_original_in_the_record_box_is_refused_on_the_spot_and_a_ledger_still_verifies() {
    if super::alone_in(module_path!(), "an_original_in_the_record_box_is_refused_on_the_spot_and_a_ledger_still_verifies") {
        return;
    }
    let at = base("box");
    let mut shell = author(&at);
    let w = put(&at.join("w.txt"), b"an original");
    let _ = apply_settled(&mut shell, Action::RecordWork { note_md: "w".into(), files: vec![w.display().to_string()], for_: None });
    let verify = |p: &Path| Action::VerifyWork { path: p.display().to_string(), work: String::new(), file: String::new(), then_to: String::new() };
    let plain = at.join("plain");
    put(&plain.join("a.txt"), b"a");
    for original in [w.clone(), put(&at.join("hello.png"), &[0x89, b'P', b'N', b'G']), plain] {
        let got = apply(&mut shell, verify(&original));
        let Applied::Trouble(f) = got else { panic!("{}: refused on the spot: {got:?}", original.display()) };
        assert_eq!(f.which(), Some(Known::NotARecord), "{}", original.display());
        assert_eq!(f.human(), t(Key::FaultWhatNotARecord));
        assert!(shell.verified.is_none(), "no verdict and no mismatch counted");
        assert!(matches!(app::door::refused(&f), zikaron_glue::door::Reply::Refused { ref code, .. } if code == "NOT_A_RECORD"), "the door says it by its code");
    }
    assert_eq!(zikaron_glue::door::desk_reason("NOT_A_RECORD").map(|(name, _)| name), Some("E_NOT_A_RECORD"), "the command line's reason");
    let ledger = shell.home.as_ref().expect("a home").root().join(zikaron_seal::envelope::LEDGER_DIR);
    assert!(matches!(apply(&mut shell, verify(&ledger)), Applied::Started(Kind::Verify)), "a ledger folder is still verified");
    let gone = apply(&mut shell, verify(&at.join("nowhere")));
    assert!(matches!(&gone, Applied::Trouble(f) if f.which() != Some(Known::NotARecord)), "a path not there stays a read error: {gone:?}");
}

#[test]
fn a_file_given_is_judged_by_the_fingerprint_it_was_signed_with() {
    if super::alone_in(module_path!(), "a_file_given_is_judged_by_the_fingerprint_it_was_signed_with") {
        return;
    }
    let at = base("given");
    let mut shell = author(&at);
    let w = put(&at.join("作品.txt"), b"the signed one");
    let dir = at.join("文件夹");
    put(&dir.join("内.txt"), b"inside");
    put(&dir.join("子").join("深.txt"), b"deeper");
    let git = repo(&at.join("仓库"));
    let mut ids = Vec::new();
    for p in [&w, &dir, &git] {
        match apply_settled(&mut shell, Action::RecordWork { note_md: String::new(), files: vec![p.display().to_string()], for_: None }) {
            Applied::RecordedBatch { ids: got, stopped: None, .. } => ids.extend(got),
            other => panic!("{}: recorded: {other:?}", p.display()),
        }
    }
    let ledger = shell.home.as_ref().expect("a home").root().join(zikaron_seal::envelope::LEDGER_DIR);
    let (bytes, _) = app::verifyx::entries_of(&ledger).expect("the ledger reads");
    for (p, id) in [&w, &dir, &git].into_iter().zip(&ids) {
        let g = app::verifyx::see_file(&p.display().to_string(), &bytes);
        assert!(matches!(&g.seen, app::verifyx::FileSeen::Read { entry: Some(e), .. } if e.eq_ignore_ascii_case(id)), "{}: found by its record: {g:?}", p.display());
        assert!(!g.absent());
    }
    let (_, dir_digests) = app::verifyx::digests_given(&dir.display().to_string()).expect("a folder");
    assert!(!dir_digests.is_empty(), "a folder by the spellings it may have been signed with");
    put(&git.join("g.txt"), b"later");
    let config = git.with_extension("gitconfig");
    for args in [&["add", "g.txt"][..], &["commit", "-q", "-m", "two"][..]] {
        let o = std::process::Command::new("git").args(args).current_dir(&git).env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", &config).env("GIT_AUTHOR_NAME", "t").env("GIT_AUTHOR_EMAIL", "").env("GIT_COMMITTER_NAME", "t").env("GIT_COMMITTER_EMAIL", "").output().expect("git runs");
        assert!(o.status.success());
    }
    let moved = app::verifyx::see_file(&git.display().to_string(), &bytes);
    assert!(moved.absent(), "a repository with a commit after signing no longer matches: {moved:?}");
    let other = put(&at.join("另一份.txt"), b"never signed");
    let g = app::verifyx::see_file(&other.display().to_string(), &bytes);
    assert!(g.absent(), "a file never signed");
    let want = zikaron::hexfmt::encode(&zikaron_glue::recording::content_of(b"never signed"));
    assert!(matches!(&g.seen, app::verifyx::FileSeen::Read { digest, .. } if *digest == want), "the fingerprint computed is said");
    let unread = app::verifyx::see_file(&at.join("没有").display().to_string(), &bytes);
    assert!(matches!(unread.seen, app::verifyx::FileSeen::Unread(_)) && !unread.absent(), "unreadable: no mismatch counted");
    let review: Result<app::verifyx::AnchorReview, String> = Err("NO_ENDPOINT".into());
    assert_eq!(app::verifyx::mismatches(None, &[], &review, None, Some(&g)), vec!["file absent".to_string()]);
    assert!(app::verifyx::mismatches(None, &[], &review, None, Some(&unread)).is_empty());
}

#[cfg(unix)]
#[test]
fn a_link_handed_in_is_read_as_what_it_points_to() {
    if super::alone_in(module_path!(), "a_link_handed_in_is_read_as_what_it_points_to") {
        return;
    }
    use std::os::unix::fs::symlink;
    let at = base("linked");
    let mut shell = author(&at);
    let w = put(&at.join("w.txt"), b"signed through a link");
    let link = |name: &str, to: &Path| {
        let l = at.join(name);
        symlink(to, &l).expect("a link");
        l
    };
    let w_link = link("latest-w", &w);
    let id = match apply_settled(&mut shell, Action::RecordWork { note_md: String::new(), files: vec![w_link.display().to_string()], for_: None }) {
        Applied::RecordedBatch { ids, stopped: None, .. } => ids.into_iter().next().expect("one record"),
        other => panic!("a link signs what it points to: {other:?}"),
    };
    assert!(matches!(app::action::dropped_source(&w_link.display().to_string()), Ok((app::anchorx::Source::File, _))), "signing reads the file behind the link");
    let ledger = shell.home.as_ref().expect("a home").root().join(zikaron_seal::envelope::LEDGER_DIR);
    let (bytes, _) = app::verifyx::entries_of(&ledger).expect("the ledger reads");
    let g = app::verifyx::see_file(&w_link.display().to_string(), &bytes);
    assert!(matches!(&g.seen, app::verifyx::FileSeen::Read { entry: Some(e), .. } if e.eq_ignore_ascii_case(&id)), "the file row finds the record of what the link points to: {g:?}");
    let g = app::verifyx::see_file(&w.display().to_string(), &bytes);
    assert!(matches!(&g.seen, app::verifyx::FileSeen::Read { entry: Some(e), .. } if e.eq_ignore_ascii_case(&id)), "and the file itself the same record");
    let kit = at.join("kit");
    put(&kit.join(zikaron_glue::names::MANIFEST), b"{}");
    assert!(matches!(app::verifyx::source_of(&link("latest-kit", &kit).display().to_string()), Ok(app::verifyx::Source::Kit(_))), "the record box reads a kit behind a link as a kit");
    let verify = |p: &Path| Action::VerifyWork { path: p.display().to_string(), work: String::new(), file: String::new(), then_to: String::new() };
    let got = apply(&mut shell, verify(&link("latest-ledger", &ledger)));
    assert!(matches!(got, Applied::Started(Kind::Verify)), "a ledger folder behind a link is verified: {got:?}");
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while shell.tasks.in_flight(Kind::Verify) && std::time::Instant::now() < until {
        let _ = shell.drain();
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let _ = shell.drain();
    let mut one = Vec::new();
    let mut stack = vec![ledger.clone()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).expect("the ledger lists").flatten() {
            let q = e.path();
            if q.is_dir() {
                stack.push(q);
            } else if q.file_name().and_then(|n| n.to_str()).and_then(zikaron_store::layout::parse_entry_file).is_some() {
                one.push(q);
            }
        }
    }
    one.sort();
    let entry = one.first().cloned().expect("an entry file");
    let mut read_one = |p: &Path| {
        let got = apply(&mut shell, verify(p));
        assert!(matches!(got, Applied::Started(Kind::Verify)), "{}: {got:?}", p.display());
        let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while shell.tasks.in_flight(Kind::Verify) && std::time::Instant::now() < until {
            let _ = shell.drain();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let _ = shell.drain();
        shell.verified.as_ref().map(|v| (v.entries, v.rejected.len()))
    };
    let direct = read_one(&entry);
    assert_eq!(direct, Some((1, 0)), "a single record file given itself is read as one entry");
    let through = read_one(&link("latest-entry", &entry));
    assert_eq!(through, direct, "a single record file behind a link is read as the file it points to");
    let got = apply(&mut shell, verify(&link("latest-note", &w)));
    assert!(matches!(&got, Applied::Trouble(f) if f.which() == Some(Known::NotARecord)), "an original behind a link is still no record: {got:?}");
    let dangling = link("dangling", &at.join("nowhere"));
    let got = apply(&mut shell, verify(&dangling));
    assert!(matches!(&got, Applied::Trouble(f) if !matches!(f.which(), Some(Known::NotARecord | Known::NotAdoptable))), "a link to nothing is a read error: {got:?}");
    let unread = app::verifyx::see_file(&dangling.display().to_string(), &bytes);
    assert!(matches!(&unread.seen, app::verifyx::FileSeen::Unread(f) if f.which() != Some(Known::NotAdoptable)), "the file row: a read error, not \"not adopted\": {unread:?}");
    assert!(matches!(app::action::dropped_source(&dangling.display().to_string()), Err(f) if f.which() != Some(Known::NotAdoptable)), "signing a link to nothing is a read error too");
}

static HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn held(keep: &dyn Fn() -> bool) {
    while HELD.load(std::sync::atomic::Ordering::SeqCst) && keep() {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

fn release() {
    HELD.store(false, std::sync::atomic::Ordering::SeqCst);
}

fn file_turn_bench(tag: &str) -> (app::shell::Shell, PathBuf, PathBuf, PathBuf) {
    let at = base(tag);
    let mut shell = author(&at);
    let w = put(&at.join("作品.txt"), b"the signed one");
    let other = put(&at.join("另一份.txt"), b"never signed");
    match apply_settled(&mut shell, Action::RecordWork { note_md: String::new(), files: vec![w.display().to_string()], for_: None }) {
        Applied::RecordedBatch { stopped: None, .. } => {}
        other => panic!("recorded: {other:?}"),
    }
    let ledger = shell.home.as_ref().expect("a home").root().join(zikaron_seal::envelope::LEDGER_DIR);
    (shell, ledger, w, other)
}

#[test]
fn removing_the_file_stops_its_fingerprint_and_keeps_the_kits_conclusion() {
    if super::alone_in(module_path!(), "removing_the_file_stops_its_fingerprint_and_keeps_the_kits_conclusion") {
        return;
    }
    let (shell, ledger, w, _) = file_turn_bench("remove");
    HELD.store(true, std::sync::atomic::Ordering::SeqCst);
    app::verifyx::set_between_reads(Some(held));
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let (_, s) = app::window::probe_file_turn(&ctx, shell, &ledger.display().to_string(), &w.display().to_string(), None, &release, 1180.0, 760.0);
    assert!(s[0].verified && s[0].file.is_none(), "the kit's conclusion first, no file: {:?}", s[0]);
    assert!(s[1].checking && s[1].texts.iter().any(|x| x == t(Key::U3Hashing)), "a file chosen: its fingerprint held mid-read: {:?}", s[1]);
    assert!(!s[2].checking, "removed: the held read stops at once, nothing waits for it to finish");
    assert!(s[2].verified && s[2].file.is_none(), "removed: the kit's conclusion stands without the file row: {:?}", s[2]);
    assert!(!s[2].texts.iter().any(|x| x == t(Key::U3Hashing)), "no spinner left: {:?}", s[2].texts);
    assert_eq!(s[2].toasts, s[1].toasts, "the stopped read says nothing");
    release();
}

#[test]
fn changing_the_file_stops_the_old_read_and_lands_the_new_ones_result() {
    if super::alone_in(module_path!(), "changing_the_file_stops_the_old_read_and_lands_the_new_ones_result") {
        return;
    }
    let (shell, ledger, w, other) = file_turn_bench("change");
    HELD.store(true, std::sync::atomic::Ordering::SeqCst);
    app::verifyx::set_between_reads(Some(held));
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let (_, s) = app::window::probe_file_turn(&ctx, shell, &ledger.display().to_string(), &other.display().to_string(), Some(&w.display().to_string()), &release, 1180.0, 760.0);
    let new = w.display().to_string();
    assert!(s[1].checking, "the first file held mid-read");
    assert!(s[2].checking && s[2].verified, "changed: the new one is read while the kit's conclusion stays: {:?}", s[2]);
    assert!(s[2].file.as_deref().is_some_and(|f| f.starts_with(&new) && f.contains("Reading")), "the file row turns for the new file: {:?}", s[2].file);
    assert!(s[2].texts.iter().any(|x| x == t(Key::U3Hashing)));
    assert!(s[3].file.as_deref().is_some_and(|f| f.starts_with(&new) && f.contains("entry: Some")), "the new file's result lands, found by its record: {:?}", s[3].file);
    assert_eq!(s[3].toasts, s[1].toasts, "neither read put up a toast");
}

#[test]
fn a_drop_lands_on_the_row_under_the_pointer() {
    if super::alone_in(module_path!(), "a_drop_lands_on_the_row_under_the_pointer") {
        return;
    }
    use app::nav::{tab, Place, View};
    let at = base("drop-at");
    let shell = author(&at);
    let one = put(&at.join("w.txt"), b"an original").display().to_string();
    let ctx = zikaron_ui::egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let work = Place::View(View::Verify, tab::VERIFY_WORK);
    let (shell, r) = app::window::probe_drop(&ctx, shell, work, std::slice::from_ref(&one), Some(t(Key::U3DropTitle)), 1180.0, 900.0);
    assert_eq!(r.verify_file, one, "dropped on the file row, the row takes it: {r:?}");
    assert!(r.verify_path.is_empty(), "the record box is left as it was: {r:?}");
    assert!(!r.faults.iter().any(|f| f == Known::NotARecord.as_str()), "nothing is refused as not a record: {r:?}");
    let (shell, r) = app::window::probe_drop(&ctx, shell, work, std::slice::from_ref(&one), Some(t(Key::KitvDrop)), 1180.0, 900.0);
    assert_eq!(r.verify_path, one, "dropped on the record box, the box takes it: {r:?}");
    assert!(r.verify_file.is_empty(), "and the file row not: {r:?}");
    let check = Place::View(View::Verify, tab::VERIFY_CHECK);
    let (_, r) = app::window::probe_drop(&ctx, shell, check, std::slice::from_ref(&one), Some(t(Key::OsTermsDrop)), 1180.0, 900.0);
    assert_eq!(r.check_terms, one, "dropped on the terms row, the terms take it: {r:?}");
    assert!(r.check_file.is_empty(), "and the file row not: {r:?}");
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn a_batch_that_ends_is_played_on_each_page_that_shows_it() {
    use app::ledgerx::Lamp;
    use zikaron_ui::egui::{self, Shape};
    use zikaron_ui::palette::{c, C};
    if super::alone_in(module_path!(), "a_batch_that_ends_is_played_on_each_page_that_shows_it") {
        return;
    }
    let (mut shell, _, _, _) = file_turn_bench("marks");
    let n = shell.queue.items.len();
    assert!(n > 0, "something queued");
    let lamps = |lamp: Lamp| move |shell: &mut app::shell::Shell| {
        shell.rows.as_mut().expect("the ledger is read").0.iter_mut().for_each(|r| r.lamp = lamp);
        shell.moved += 1;
    };
    fn left(out: &egui::FullOutput) -> usize {
        fn walk(s: &Shape) -> usize {
            match s {
                Shape::Vec(v) => v.iter().map(walk).sum(),
                Shape::Rect(r) => usize::from(r.fill == c(C::Warn) && r.rect.size() == egui::vec2(11.0, 2.5)),
                _ => 0,
            }
        }
        out.shapes.iter().map(|s| walk(&s.shape)).sum()
    }
    let view = |v, tab| app::nav::Place::View(v, tab);
    for (page, place) in [("ledger", view(app::nav::View::Log, 0)), ("pending", view(app::nav::View::Works, app::nav::tab::WORKS_PENDING))] {
        let ctx = egui::Context::default();
        let _ = zikaron_ui::skin::dress(&ctx);
        let runs;
        (shell, runs) = app::window::probe_turned(&ctx, shell, place, 8, &[&lamps(Lamp::Submitted), &lamps(Lamp::Anchored)], 1180.0, 1400.0);
        let (before, after) = (&runs[0], &runs[1]);
        assert_eq!(before.iter().map(left).sum::<usize>(), 0, "{page}: waiting, nothing ends");
        let seen: Vec<usize> = after.iter().map(left).collect();
        assert_eq!(seen[0], n, "{page}: each entry's mark starts from what it was: {seen:?}");
        assert_eq!(seen[1..].iter().sum::<usize>(), 0, "{page}: and is on its way at once, one time: {seen:?}");
    }
}

#[test]
fn on_a_desktop_a_recorded_file_is_named_by_its_own_path_and_no_original_is_kept() {
    if super::alone_in(module_path!(), "on_a_desktop_a_recorded_file_is_named_by_its_own_path_and_no_original_is_kept") {
        return;
    }
    let at = base("no-originals");
    let file = put(&at.join("work.txt"), b"work");
    let mut shell = author(&at);
    assert!(app::originals::of(&file.display().to_string()).is_none() && app::originals::to_carry().is_none() && app::originals::names().is_empty());
    assert!(matches!(apply_settled(&mut shell, Action::RecordWork { note_md: String::new(), files: vec![file.display().to_string()], for_: None }), Applied::RecordedBatch { stopped: None, .. }));
    let machine = app::home::machine_dir().expect("the machine");
    let rows = app::recordsx::read(&machine).expect("the index");
    let row = rows.iter().find(|r| r.content == zikaron::hexfmt::encode(&zikaron::cryptox::sha256(b"work"))).expect("the record");
    let whole = zikaron_os::plain_path(std::fs::canonicalize(&file).expect("there")).display().to_string();
    assert_eq!((row.name.as_str(), row.path.as_str()), ("work.txt", whole.as_str()));
    assert!(!machine.join(app::originals::rel()).exists(), "victim: a desktop backup an older version refuses for a file it does not know");
    let _ = std::fs::remove_dir_all(&at);
}
