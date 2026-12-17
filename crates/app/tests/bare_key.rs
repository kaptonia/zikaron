use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use zikaron::json::Value;

#[path = "support/old_grant.rs"]
mod old_grant;

const BIN: &str = env!("CARGO_BIN_EXE_zikaron");
const WRITER: [u8; 32] = [0x21; 32];
const GRANTEE: [u8; 32] = [0x2a; 32];

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch(tag: &str) -> Scratch {
    let p = std::env::temp_dir().join(format!("zk-cli-bare-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(p.join("home")).expect("a scratch place");
    Scratch(p)
}

fn run(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(BIN)
        .args(args)
        .current_dir(dir)
        .env(zikaron_os::HOME_VAR, dir.join("home"))
        .env("LANG", "en_US.UTF-8")
        .env("ZKA_TIMEOUT_SECS", "5")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANGUAGE")
        .output()
        .expect("runs");
    let err = String::from_utf8_lossy(&o.stderr).lines().take(2).collect::<Vec<_>>().join("\n");
    (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).into_owned(), err)
}

fn member(out: &str, k: &str) -> Value {
    zikaron::json::parse(out.as_bytes()).ok().and_then(|v| v.member(k).cloned()).unwrap_or(Value::Null)
}

fn reason_token(out: &str) -> (Option<String>, Option<String>) {
    (member(out, "reason").as_str().map(str::to_string), member(out, "token").as_str().map(str::to_string))
}

fn key_file(dir: &Path, name: &str, key: &[u8; 32]) -> String {
    let p = dir.join(name);
    let mut o = zikaron_os::Options::new();
    o.write(true).create_new(true);
    zikaron_os::owner_only(&mut o).open(&p).expect("the file").write_all(zikaron::hexfmt::encode(key).as_bytes()).expect("its bytes");
    p.display().to_string()
}

fn ledger_with_grant(dir: &Path) -> (String, String, String) {
    let l = dir.join("ledger").display().to_string();
    let k = key_file(dir, "writer.key", &WRITER);
    let (c, out, err) = run(dir, &["init", "--ledger", &l, "--key-file", &k, "--statement", "start"]);
    assert_eq!(c, 0, "{out} {err}");
    let work = format!("0x{}", "c2".repeat(32));
    let grantee = zikaron::hexfmt::encode(&zikaron::cryptox::address_of_privkey(&GRANTEE).expect("an address"));
    let gid = old_grant::old_grant(Path::new(&l), &zikaron::hexfmt::encode(&WRITER), &grantee, &work, &format!("0x{}", "55".repeat(32)));
    (l, k, gid)
}

#[test]
fn a_grant_package_from_a_plain_folder_is_sealed_as_a_record_package_is() {
    let w = scratch("gp-to");
    let (l, _, gid) = ledger_with_grant(&w.0);
    let out = w.0.join("pkg");
    let o = out.display().to_string();
    let addr = zikaron::hexfmt::encode(&zikaron::cryptox::address_of_privkey(&GRANTEE).expect("an address"));
    let forms: Vec<(Vec<&str>, &str)> = vec![
        (vec!["--to", "0x12"], "E_ARGS --to"),
        (vec!["--to", &addr], "E_ARGS --endpoint"),
        (vec!["--to", &addr, "--endpoint", "31337=http://127.0.0.1:1"], "E_ARGS #"),
        (vec!["--endpoint", "11155111=http://127.0.0.1:1"], "E_ARGS --endpoint"),
        (vec!["--proxy", "none"], "E_ARGS --proxy"),
    ];
    for (more, first) in forms {
        let mut args = vec!["grant-package", "--ledger", &l, "--grant", &gid, "--out", &o];
        args.extend(more.iter().copied());
        let (c, so, e) = run(&w.0, &args);
        assert_eq!((c, so.as_str()), (2, ""), "{more:?}: {e}");
        assert!(e.starts_with(first), "{more:?}: {e}");
        assert!(!out.exists(), "{more:?}: nothing at --out");
    }
    let (c, so, e) = run(&w.0, &["grant-package", "--ledger", &l, "--grant", &gid, "--out", &o, "--to", &addr, "--endpoint", "11155111=http://127.0.0.1:1", "--proxy", "none"]);
    assert_eq!((c, reason_token(&so)), (4, (Some("E_ADDRESSED".into()), Some("ADDRESS_CHAIN_UNREAD".into()))), "{so} {e}");
    assert!(std::fs::read_dir(&out).map(|d| d.count() == 0).unwrap_or(true), "zero bytes");
    let (c, so, e) = run(&w.0, &["grant-package", "--ledger", &l, "--grant", &gid, "--out", &o]);
    assert_eq!((c, member(&so, "sealed")), (0, Value::Bool(false)), "{so} {e}");
}

#[test]
fn a_plain_folder_is_put_on_chain_with_its_key() {
    let w = scratch("anchor");
    let (l, k, _) = ledger_with_grant(&w.0);
    let node = "11155111=http://127.0.0.1:1";
    let forms: Vec<(Vec<&str>, &str)> = vec![
        (vec!["--key-file", &k, "--endpoint", node, "--form", "registry"], "E_ARGS --form"),
        (vec!["--key-file", &k, "--endpoint", node, "--registry", "0x0000000000000000000000000000000000000001"], "E_ARGS --registry"),
        (vec!["--key-file", &k, "--endpoint", node, "--hash", "0x00"], "E_ARGS --hash"),
        (vec!["--key-file", &k, "--endpoint", node, "--calldata", "0x00"], "E_ARGS --calldata"),
        (vec!["--key-file", &k], "E_ARGS --endpoint"),
        (vec!["--key-file", &k, "--endpoint", "31337=http://127.0.0.1:1"], "E_ARGS --endpoint"),
        (vec!["--key-file", &k, "--endpoint", node, "--endpoint", "1=http://127.0.0.1:1"], "E_ARGS --endpoint"),
        (vec!["--endpoint", node], "E_ARGS --key"),
    ];
    for (more, first) in forms {
        let mut args = vec!["anchor", "--ledger", &l];
        args.extend(more.iter().copied());
        let (c, so, e) = run(&w.0, &args);
        assert_eq!((c, so.as_str()), (2, ""), "{more:?}: {e}");
        assert!(e.starts_with(first), "{more:?}: {e}");
    }
    let (c, so, e) = run(&w.0, &["anchor", "--ledger", &l, "--key-file", &k, "--endpoint", node, "--proxy", "none"]);
    assert_eq!((c, member(&so, "reason")), (4, Value::Str("E_UNREACHABLE".into())), "{so} {e}");
    assert!(member(&so, "tx").as_str().is_none(), "nothing signed or sent: {so}");
}

#[test]
fn a_package_copy_behind_the_book_is_not_judged_from() {
    let w = scratch("gp-book");
    let (l, k, gid) = ledger_with_grant(&w.0);
    assert_eq!(run(&w.0, &["revoke", "--ledger", &l, "--key-file", &k, "--grant", &gid]).0, 0, "revoked by its entry");
    let pkg = w.0.join("pkg");
    let (c, so, e) = run(&w.0, &["grant-package", "--ledger", &l, "--grant", &gid, "--out", &pkg.display().to_string()]);
    assert_eq!(c, 0, "{so} {e}");
    let path = member(&so, "path").as_str().expect("the package").to_string();
    let (c, so, e) = run(&w.0, &["grant-package", "--package", &path]);
    assert_eq!((c, verdict(&so)), (1, Value::Str("FAIL".into())), "judged from the copy: {so} {e}");
    assert_eq!(member(&so, "ok"), Value::Bool(false), "the shell's own answer says ok at its head, false beside exit 1: {so}");
    let me = zikaron::hexfmt::encode(&zikaron::cryptox::address_of_privkey(&WRITER).expect("an address"));
    let fragment = Value::Obj(vec![("anchors".into(), Value::Arr(Vec::new())), ("basis".into(), Value::Obj(vec![("chains".into(), Value::Arr(Vec::new()))]))]);
    let reading = Value::Obj(vec![("book".into(), Value::Arr(vec![Value::Obj(vec![("key".into(), Value::Str(format!("0x{}", "44".repeat(20)))), ("root".into(), Value::Str(me))])])), ("fragment".into(), fragment)]);
    std::fs::write(w.0.join("book-reading.json"), zikaron::json::canon_bytes(&reading)).expect("write");
    let bare = Value::Obj(vec![("fragment".into(), reading.member("fragment").cloned().expect("a fragment"))]);
    std::fs::write(w.0.join("bare-reading.json"), zikaron::json::canon_bytes(&bare)).expect("write");
    let (c, so, e) = run(&w.0, &["grant-package", "--package", &path, "--fragment", "bare-reading.json"]);
    assert_eq!((c, verdict(&so)), (1, Value::Str("FAIL".into())), "no book: judged from the copy: {so} {e}");
    for flag in ["--book", "--fragment"] {
        let (c, so, e) = run(&w.0, &["grant-package", "--package", &path, flag, "book-reading.json"]);
        assert_ne!(verdict(&so), Value::Str("FAIL".into()), "{flag}: behind the book, not judged from the copy: {so} {e}");
        assert_eq!(c, 3, "{flag}: {so} {e}");
        assert_eq!(member(&so, "ok"), Value::Bool(false), "{flag}: neither yes nor no is not ok: {so}");
        assert!(member(&so, "check").member("verdict").is_some() && member(&so, "package").member("verdict").is_some(), "{flag}: check and package stand under it as they were: {so}");
    }
}

fn verdict(out: &str) -> Value {
    member(out, "check").member("verdict").cloned().unwrap_or(Value::Null)
}

#[test]
fn processes_writing_one_plain_folder_at_once_write_one_line_and_never_fork_it() {
    let w = scratch("race");
    let l = w.0.join("ledger").display().to_string();
    let k = key_file(&w.0, "writer.key", &WRITER);
    assert_eq!(run(&w.0, &["init", "--ledger", &l, "--key-file", &k, "--statement", "start"]).0, 0);
    let files: Vec<String> = (0..8)
        .map(|i| {
            let p = w.0.join(format!("f{i}.txt"));
            std::fs::write(&p, format!("file {i}")).expect("a file");
            p.display().to_string()
        })
        .collect();
    let ran: Vec<(i32, String, String)> = std::thread::scope(|s| {
        let all: Vec<_> = files.iter().map(|f| s.spawn(|| run(&w.0, &["history", "--ledger", &l, "--key-file", &k, "--file", f]))).collect();
        all.into_iter().map(|h| h.join().expect("a writer")).collect()
    });
    let mut seqs: Vec<u64> = ran.iter().map(|(c, so, e)| {
        assert_eq!(*c, 0, "every writer lands: {so} {e}");
        member(so, "seq").as_int().expect("a seq")
    }).collect();
    seqs.sort_unstable();
    assert_eq!(seqs, (1..=8).collect::<Vec<u64>>(), "one line: each writer read the tip the one before it wrote");
    let (c, so, e) = run(&w.0, &["history", "--ledger", &l, "--key-file", &k, "--file", &files[0]]);
    assert_eq!((c, member(&so, "seq")), (0, Value::Int(9)), "the ledger is not forked: {so} {e}");
    let beside: Vec<String> = std::fs::read_dir(&w.0).expect("the parent").filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.contains("zks-lock")).collect();
    if cfg!(unix) {
        assert!(beside.is_empty(), "no lock file beside the folder: the folder itself is locked: {beside:?}");
    } else {
        assert_eq!(beside, vec![".ledger.zks-lock".to_string()], "the one lock file beside the folder, named after it");
    }
    let inside: Vec<String> = std::fs::read_dir(&l).expect("the folder").filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    assert!(inside.iter().all(|n| n.ends_with(".entry")), "nothing but entries in the folder: {inside:?}");
}

#[cfg(unix)]
#[test]
fn with_no_machine_folder_a_plain_write_and_a_direct_send_are_refused_by_its_name() {
    let w = scratch("nomachine");
    let (l, k, _) = ledger_with_grant(&w.0);
    let bare = |args: &[&str]| -> (i32, String, String) {
        let o = Command::new(BIN)
            .args(args)
            .current_dir(&w.0)
            .env_remove(zikaron_os::HOME_VAR)
            .env_remove(zikaron_os::DATA_VAR)
            .env("LANG", "en_US.UTF-8")
            .env("ZKA_TIMEOUT_SECS", "5")
            .env_remove("LC_ALL")
            .env_remove("LC_MESSAGES")
            .env_remove("LANGUAGE")
            .output()
            .expect("runs");
        (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
    };
    let note = w.0.join("note.txt");
    std::fs::write(&note, "a note").expect("a file");
    let before = std::fs::read_dir(&l).expect("the folder").count();
    let hash = format!("0x{}", "ab".repeat(32));
    let forms: Vec<Vec<&str>> = vec![
        vec!["history", "--ledger", &l, "--key-file", &k, "--file", note.to_str().unwrap_or_default()],
        vec!["anchor", "--key-file", &k, "--form", "registry", "--registry", "0x0000000000000000000000000000000000000001", "--endpoint", "11155111=http://127.0.0.1:1", "--hash", &hash],
    ];
    for args in forms {
        let (c, so, e) = bare(&args);
        assert_eq!((c, reason_token(&so)), (1, (Some("E_NO_MACHINE".to_string()), Some("NO_HOME".to_string()))), "{}: {so} {e}", args[0]);
        assert!(e.contains("This machine's data folder cannot be found"), "{}: the line says what is missing: {e}", args[0]);
    }
    assert_eq!(std::fs::read_dir(&l).expect("the folder").count(), before, "not a byte written");
}

#[cfg(unix)]
#[test]
fn processes_writing_one_plain_folder_under_a_parent_that_cannot_be_written_still_write_one_line() {
    let w = scratch("race-shut");
    let parent = w.0.join("shut");
    std::fs::create_dir_all(&parent).expect("a parent");
    let l = parent.join("ledger").display().to_string();
    let k = key_file(&w.0, "writer.key", &WRITER);
    assert_eq!(run(&w.0, &["init", "--ledger", &l, "--key-file", &k, "--statement", "start"]).0, 0);
    let files: Vec<String> = (0..6)
        .map(|i| {
            let p = w.0.join(format!("g{i}.txt"));
            std::fs::write(&p, format!("file {i}")).expect("a file");
            p.display().to_string()
        })
        .collect();
    {
        let mut p = std::fs::metadata(&parent).expect("its mode").permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&parent, p).expect("shut the parent");
    }
    let ran: Vec<(i32, String, String)> = std::thread::scope(|s| {
        let all: Vec<_> = files.iter().map(|f| s.spawn(|| run(&w.0, &["history", "--ledger", &l, "--key-file", &k, "--file", f]))).collect();
        all.into_iter().map(|h| h.join().expect("a writer")).collect()
    });
    let after = run(&w.0, &["history", "--ledger", &l, "--key-file", &k, "--file", &files[0]]);
    {
        let mut p = std::fs::metadata(&parent).expect("its mode").permissions();
        p.set_readonly(false);
        std::fs::set_permissions(&parent, p).expect("open the parent again");
    }
    let mut seqs: Vec<u64> = ran
        .iter()
        .map(|(c, so, e)| {
            assert_eq!(*c, 0, "every writer lands: {so} {e}");
            assert!(e.is_empty(), "no line says the write went unlocked: {e}");
            member(so, "seq").as_int().expect("a seq")
        })
        .collect();
    seqs.sort_unstable();
    assert_eq!(seqs, (1..=6).collect::<Vec<u64>>(), "one line under a parent that cannot be written");
    assert_eq!((after.0, member(&after.1, "seq")), (0, Value::Int(7)), "the ledger is not forked: {} {}", after.1, after.2);
}

#[test]
fn a_package_path_a_kit_keeps_for_itself_is_refused_by_the_package_naming_rule() {
    let w = scratch("own-path");
    let l = w.0.join("ledger").display().to_string();
    let k = key_file(&w.0, "writer.key", &WRITER);
    assert_eq!(run(&w.0, &["init", "--ledger", &l, "--key-file", &k, "--statement", "start"]).0, 0);
    let f = w.0.join("mine.md");
    std::fs::write(&f, "the author's own note").expect("a file");
    for own in zikaron_glue::kitnames::kit_own() {
        let out = w.0.join(format!("kit-{own}"));
        let spec = format!("{own}={}", f.display());
        let (c, so, e) = run(&w.0, &["kit-export", "--ledger", &l, "--out", &out.display().to_string(), "--file", &spec]);
        assert_eq!((c, reason_token(&so)), (1, (Some("E_KIT_PATH".to_string()), Some("OWN_NAME".to_string()))), "{own}: {so} {e}");
        assert_eq!(member(&so, "path"), Value::Str(own.to_string()), "{own}: the path named");
        assert!(!out.exists(), "{own}: nothing written");
    }
    for own in zikaron_glue::kitnames::kit_own() {
        let out = w.0.join(format!("kit-under-{own}"));
        let spec = format!("{own}/inside.md={}", f.display());
        let (c, so, e) = run(&w.0, &["kit-export", "--ledger", &l, "--out", &out.display().to_string(), "--file", &spec]);
        assert_eq!((c, reason_token(&so)), (1, (Some("E_KIT_PATH".to_string()), Some("OWN_NAME".to_string()))), "{own}/inside.md: a path under a name the kit keeps; victim: one told of a disk error instead of the naming rule: {so} {e}");
    }
    let (c, so, e) = run(&w.0, &["kit-export", "--ledger", &l, "--out", &w.0.join("kit-ok").display().to_string(), "--file", &format!("mine.md={}", f.display())]);
    assert_eq!(c, 0, "another name lands: {so} {e}");
}
