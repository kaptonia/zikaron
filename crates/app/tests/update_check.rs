use app::update::{self as u, Checked, Fetched, Landed, Listed, Phase, Release, Say};

fn tmp(tag: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("zikaron-update-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("a scratch folder");
    p
}

fn name(v: u::Version) -> Option<String> {
    u::name_for(v, "macos", "aarch64", false, false)
}

fn release(tag: &str, names: &[&str], draft: bool, pre: bool) -> String {
    let assets: Vec<String> = names.iter().map(|n| format!(r#"{{"name":"{n}","browser_download_url":"https://h.test/{n}","size":7}}"#)).collect();
    format!(r#"{{"tag_name":"{tag}","draft":{draft},"prerelease":{pre},"published_at":"2026-12-20T08:00:00Z","assets":[{}]}}"#, assets.join(","))
}

fn full(v: &str) -> String {
    release(&format!("v{v}"), &[&format!("ZIKARON-{v}-macos-arm64.dmg"), u::SUMS, &format!("zikaron-{v}.zkit")], false, false)
}

fn pick(rows: &[String]) -> Option<Listed> {
    u::pick(format!("[{}]", rows.join(",")).as_bytes(), (0, 2, 2), &name)
}

fn version_of(l: &Option<Listed>) -> Option<u::Version> {
    match l {
        Some(Listed::Newer(r)) => Some(r.version),
        _ => None,
    }
}

#[test]
fn only_a_higher_published_release_with_this_machines_package_its_sums_and_one_record_package_is_offered() {
    assert_eq!(pick(&[full("0.2.2"), full("0.2.1")]), Some(Listed::Current), "this version and lower");
    assert_eq!(pick(&[release("v0.2.3", &["ZIKARON-0.2.3-macos-arm64.dmg", u::SUMS, "z.zkit"], true, false), release("v0.2.4", &["ZIKARON-0.2.4-macos-arm64.dmg", u::SUMS, "z.zkit"], false, true)]), Some(Listed::Current), "draft and prerelease");
    assert_eq!(version_of(&pick(&[full("0.2.3"), full("0.10.0"), full("0.2.2")])), Some((0, 10, 0)), "the highest, by number not by text");
    assert_eq!(pick(&[release("v0.2.3", &["ZIKARON-0.2.3-macos-arm64.dmg", "z.zkit"], false, false)]), Some(Listed::Current), "no sums");
    assert_eq!(pick(&[release("v0.2.3", &["ZIKARON-0.2.3-macos-arm64.dmg", u::SUMS], false, false)]), Some(Listed::Current), "no record package");
    assert_eq!(pick(&[release("v0.2.3", &["ZIKARON-0.2.3-macos-arm64.dmg", u::SUMS, "a.zkit", "b.zkit"], false, false)]), Some(Listed::Current), "two record packages");
    assert_eq!(pick(&[release("v0.2.3", &["ZIKARON-0.2.3-windows-x86_64.zip", u::SUMS, "z.zkit"], false, false)]), Some(Listed::NoPackage((0, 2, 3))), "no package for this machine");
    assert_eq!(pick(&[full("0.2.3"), release("v0.2.4", &["ZIKARON-0.2.4-windows-x86_64.zip", u::SUMS, "z.zkit"], false, false)]), Some(Listed::NoPackage((0, 2, 4))), "a higher release lacks this machine's package");
    assert_eq!(pick(&[release("0.2.3", &["ZIKARON-0.2.3-macos-arm64.dmg", u::SUMS, "z.zkit"], false, false), release("v0.2.3.1", &[], false, false)]), Some(Listed::Current), "tags not of the form");
    assert_eq!(u::pick(b"{\"message\":\"rate limited\"}", (0, 2, 2), &name), None, "an answer not a list");
    let Some(Listed::Newer(r)) = pick(&[full("0.2.3")]) else { panic!("found") };
    assert_eq!((r.published.as_str(), r.package.name.as_str(), r.kit.name.as_str()), ("2026-12-20", "ZIKARON-0.2.3-macos-arm64.dmg", "zikaron-0.2.3.zkit"));
}

#[test]
fn versions_read_three_numbers_and_nothing_else() {
    assert_eq!(u::version_of("0.2.3"), Some((0, 2, 3)));
    assert_eq!(u::version_of("999999999.0.0"), Some((999_999_999, 0, 0)));
    for bad in ["", "0.2", "0.2.3.4", "0.2.x", "1000000000.0.0", "0..3", "-1.2.3", "+1.2.3", " 0.2.3"] {
        assert_eq!(u::version_of(bad), None, "{bad:?}");
    }
    assert_eq!(u::tag_version("v0.2.3"), Some((0, 2, 3)));
    assert_eq!(u::tag_version("0.2.3"), None);
}

#[test]
fn each_machine_takes_its_one_package_form() {
    let v = (0, 2, 3);
    assert_eq!(u::name_for(v, "macos", "aarch64", false, false).as_deref(), Some("ZIKARON-0.2.3-macos-arm64.dmg"));
    assert_eq!(u::name_for(v, "linux", "x86_64", false, false).as_deref(), Some("zikaron-desk_0.2.3_amd64.deb"));
    assert_eq!(u::name_for(v, "linux", "x86_64", true, false).as_deref(), Some("ZIKARON-0.2.3-x86_64.AppImage"));
    assert_eq!(u::name_for(v, "windows", "x86_64", false, false).as_deref(), Some("ZIKARON-0.2.3-windows-x86_64.zip"), "a folder unpacked by hand takes the archive");
    assert_eq!(u::name_for(v, "windows", "x86_64", false, true).as_deref(), Some("ZIKARON-0.2.3-windows-x86_64.msi"), "a machine the installer set up takes the installer");
    assert_eq!(u::name_for(v, "macos", "aarch64", false, true).as_deref(), Some("ZIKARON-0.2.3-macos-arm64.dmg"), "only Windows has an installer form");
    assert_eq!(u::name_for(v, "macos", "x86_64", false, false), None, "no package for this architecture");
    assert_eq!(u::name_for(v, "freebsd", "x86_64", false, false), None);
}

#[test]
fn an_installed_windows_machine_is_offered_only_a_release_carrying_the_installer() {
    let installed = |v: u::Version| u::name_for(v, "windows", "x86_64", false, true);
    let unpacked = |v: u::Version| u::name_for(v, "windows", "x86_64", false, false);
    let zip_only = release("v0.2.3", &["ZIKARON-0.2.3-windows-x86_64.zip", u::SUMS, "z.zkit"], false, false);
    let both = release("v0.2.3", &["ZIKARON-0.2.3-windows-x86_64.zip", "ZIKARON-0.2.3-windows-x86_64.msi", u::SUMS, "z.zkit"], false, false);
    let of = |rows: &[String], name: &dyn Fn(u::Version) -> Option<String>| u::pick(format!("[{}]", rows.join(",")).as_bytes(), (0, 2, 2), name);
    assert_eq!(of(std::slice::from_ref(&zip_only), &installed), Some(Listed::NoPackage((0, 2, 3))), "never the archive in its place");
    assert!(matches!(of(std::slice::from_ref(&both), &installed), Some(Listed::Newer(r)) if r.package.name == "ZIKARON-0.2.3-windows-x86_64.msi"));
    assert!(matches!(of(std::slice::from_ref(&both), &unpacked), Some(Listed::Newer(r)) if r.package.name == "ZIKARON-0.2.3-windows-x86_64.zip"));
}

#[test]
fn a_sums_line_names_the_file_exactly() {
    let d = "ab".repeat(32);
    let sums = format!("{d}  ZIKARON-0.2.3-macos-arm64.dmg\r\n{}  *zikaron-0.2.3-src.tar.gz\n{}  short.bin\n", "cd".repeat(32), "ef".repeat(8));
    assert_eq!(u::sums_line(sums.as_bytes(), "ZIKARON-0.2.3-macos-arm64.dmg"), Some(format!("0x{d}")));
    assert_eq!(u::sums_line(sums.as_bytes(), "zikaron-0.2.3-src.tar.gz"), Some(format!("0x{}", "cd".repeat(32))), "binary mark");
    assert_eq!(u::sums_line(sums.as_bytes(), "short.bin"), None, "not a sha256");
    assert_eq!(u::sums_line(sums.as_bytes(), "ZIKARON-0.2.3-macos-arm64"), None, "a prefix is not the name");
    assert_eq!(u::sums_line(&[0xff, 0xfe], "x"), None);
}

#[test]
fn the_state_file_keeps_only_its_own_form_and_a_bare_package_name() {
    let dir = tmp("kept");
    let k = u::Kept { checked: 7, version: Some((0, 2, 3)), package: Some("p.dmg".into()), digest: Some("0x01".into()), verified: true, block: Some(9) };
    u::write_kept(&dir, &k).expect("written");
    assert_eq!(u::read_kept(&dir), k);
    assert_eq!(u::kept_of(br#"{"form":"another/1","checked":7}"#), None);
    let up = u::kept_of(format!(r#"{{"form":"{}","package":"../x.dmg","checked":1}}"#, u::FORM).as_bytes()).expect("read");
    assert_eq!(up.package, None, "a path out of the folder is not a package name");
}

fn laid(dir: &std::path::Path, bytes: &[u8], v: u::Version, verified: bool) -> String {
    std::fs::write(dir.join("p.dmg"), bytes).expect("package");
    std::fs::write(dir.join("stray.part"), b"x").expect("stray");
    let d = u::digest_of_file(&dir.join("p.dmg")).expect("digest");
    u::write_kept(dir, &u::Kept { checked: 5, version: Some(v), package: Some("p.dmg".into()), digest: Some(d.clone()), verified, block: verified.then_some(12) }).expect("kept");
    d
}

#[test]
fn a_restart_restores_only_a_verified_higher_package_whose_digest_still_matches() {
    let dir = tmp("restore");
    let d = laid(&dir, b"package", (0, 2, 3), true);
    let (k, ready) = u::restore(&dir, (0, 2, 2));
    assert_eq!(ready.as_ref().map(|r| (r.version, r.digest.clone(), r.block)), Some(((0, 2, 3), d, 12)));
    assert_eq!(k.checked, 5);
    assert!(!dir.join("stray.part").exists(), "strays go");
    for (tag, here, verified, bend) in [("reached", (0, 2, 3), true, false), ("unverified", (0, 2, 2), false, false), ("bent", (0, 2, 2), true, true)] {
        let dir = tmp(tag);
        let _ = laid(&dir, b"package", (0, 2, 3), verified);
        if bend {
            std::fs::write(dir.join("p.dmg"), b"packagf").expect("bent");
        }
        let (k, ready) = u::restore(&dir, here);
        assert!(ready.is_none(), "{tag}");
        assert!(!dir.join("p.dmg").exists(), "{tag}: the package goes");
        assert_eq!((k.version, k.checked), (None, 5), "{tag}: the last check stays");
    }
}

#[test]
fn opening_hashes_the_package_again_first() {
    let dir = tmp("open");
    let d = laid(&dir, b"package", (0, 2, 3), true);
    let r = u::Ready { version: (0, 2, 3), path: dir.join("p.dmg"), digest: d, block: 12 };
    assert_eq!(u::open_checked(&r, &|_, _| true), u::Did::Opened);
    assert_eq!(u::open_checked(&r, &|_, _| false), u::Did::Nothing, "the system could not open it");
    std::fs::write(&r.path, b"swapped").expect("swap");
    let opened = std::cell::Cell::new(false);
    assert_eq!(u::open_checked(&r, &|_, _| { opened.set(true); true }), u::Did::Unmatched((0, 2, 3)));
    assert!(!opened.get(), "a changed package is never opened");
}

#[test]
fn the_package_is_opened_as_its_own_form() {
    let dir = tmp("forms");
    for (name, form) in [("ZIKARON-0.2.3-windows-x86_64.msi", u::Form::Msi), ("ZIKARON-0.2.3-windows-x86_64.zip", u::Form::Zip), ("ZIKARON-0.2.3-macos-arm64.dmg", u::Form::Dmg)] {
        std::fs::write(dir.join(name), b"package").expect("package");
        let r = u::Ready { version: (0, 2, 3), path: dir.join(name), digest: u::digest_of_file(&dir.join(name)).expect("digest"), block: 12 };
        let seen = std::cell::Cell::new(None);
        assert_eq!(u::open_checked(&r, &|_, f| { seen.set(f); true }), u::Did::Opened);
        assert_eq!(seen.get(), Some(form), "{name}");
    }
}

fn rel(v: u::Version) -> Release {
    let a = |n: &str| u::Asset { name: n.into(), url: format!("https://h.test/{n}"), size: 1 };
    Release { version: v, published: "2026-12-20".into(), package: a("p.dmg"), sums: a(u::SUMS), kit: a("k.zkit") }
}

#[test]
fn a_found_release_is_told_once_a_run_or_fetched_when_downloading_is_on() {
    let mut st = u::State::default();
    let found = Landed::Checked { at: 1, got: Checked::Listed(Listed::Newer(rel((0, 2, 3)))) };
    assert_eq!(st.landed(&found, false), None);
    assert_eq!(st.say.take(), Some(Say::CanUpdate((0, 2, 3))));
    assert_eq!(st.landed(&found, false), None);
    assert_eq!(st.say.take(), None, "once a run");
    assert_eq!(st.landed(&found, true), Some(rel((0, 2, 3))), "downloading on: fetched");
    let ready = u::Ready { version: (0, 2, 3), path: "p".into(), digest: "0x".into(), block: 3 };
    let _ = st.landed(&Landed::Fetched { release: rel((0, 2, 3)), got: Fetched::Ready(ready.clone()) }, false);
    assert_eq!((st.phase.clone(), st.say.take()), (Phase::Ready(ready.clone()), Some(Say::Ready((0, 2, 3)))));
    assert_eq!(st.landed(&found, true), None, "the same version already downloaded is not fetched again");
    let _ = st.landed(&Landed::Checked { at: 2, got: Checked::Unreached("down".into()) }, false);
    assert_eq!(st.phase, Phase::Ready(ready), "a later miss keeps the downloaded package");
    for (got, want) in [
        (Fetched::SumsFailed, Phase::Failed { release: rel((0, 2, 4)), sums: true }),
        (Fetched::ChainFailed("otherDigest"), Phase::Failed { release: rel((0, 2, 4)), sums: false }),
        (Fetched::Unverified("no node".into()), Phase::Unverified(rel((0, 2, 4)))),
        (Fetched::Cancelled, Phase::Found(rel((0, 2, 4)))),
        (Fetched::Unreached("cut".into()), Phase::Unreached),
    ] {
        let _ = st.landed(&Landed::Fetched { release: rel((0, 2, 4)), got }, false);
        assert_eq!(st.phase, want);
        assert_eq!(st.say.take(), None, "no notice but for a verified package");
    }
}

#[test]
fn only_a_window_or_a_source_set_for_a_test_goes_online() {
    u::set_source(None);
    assert!(!u::may_go(false));
    assert!(u::may_go(true));
}

#[test]
fn this_machines_version_is_the_one_set_for_a_test_and_else_its_own() {
    let own = u::version_of(app::about::VERSION).expect("this build's version");
    u::set_here(None);
    assert_eq!(u::here(), own, "nothing set: this build's own");
    u::set_here(Some((0, 2, 2)));
    assert_eq!(u::here(), (0, 2, 2), "set: the one set");
    u::set_here(None);
    assert_eq!(u::here(), own, "taken away: this build's own again");
}

#[test]
fn the_default_source_reads_the_registry_of_the_deploy_tables_mainnet_row() {
    u::set_source(None);
    let mainnet = app::deploy::named("mainnet").expect("the deploy table's mainnet row");
    let src = u::source();
    assert_eq!(src.registry, mainnet.registry, "the registry the update is held by");
    assert_eq!(src.registry, app::own::UPDATE_REGISTRY);
    assert_eq!(src.chain, mainnet.chain_id);
}

static PRESSED: std::sync::Mutex<Vec<(std::path::PathBuf, Option<u::Form>)>> = std::sync::Mutex::new(Vec::new());

fn stand_in(path: &std::path::Path, form: Option<u::Form>) -> bool {
    PRESSED.lock().unwrap_or_else(|e| e.into_inner()).push((path.to_path_buf(), form));
    true
}

#[test]
fn install_opens_through_the_platform_unless_a_stand_in_is_set_and_then_through_the_stand_in() {
    assert!(std::ptr::fn_addr_eq(u::opener(), app::platform::open_package as u::Opener), "no stand-in: the platform's own opener");
    let dir = tmp("opener");
    let name = "ZIKARON-0.2.3-macos-arm64.dmg";
    std::fs::write(dir.join(name), b"package").expect("package");
    let r = u::Ready { version: (0, 2, 3), path: dir.join(name), digest: u::digest_of_file(&dir.join(name)).expect("digest"), block: 12 };
    let ctx = zikaron_ui::egui::Context::default();
    let mut shell = app::shell::Shell::boot(zikaron_ui::skin::dress(&ctx));
    shell.update.phase = Phase::Ready(r.clone());
    u::set_opener(Some(stand_in));
    let said = app::action::apply(&mut shell, app::action::Action::OpenUpdate);
    u::set_opener(None);
    assert_eq!(said, app::action::Applied::Update(u::Did::Opened));
    assert_eq!(*PRESSED.lock().unwrap_or_else(|e| e.into_inner()), vec![(r.path.clone(), Some(u::Form::Dmg))], "Install went to the stand-in, once, as the package's own form");
    assert!(std::ptr::fn_addr_eq(u::opener(), app::platform::open_package as u::Opener), "the stand-in taken away: the platform's opener again");
    let _ = std::fs::remove_dir_all(&dir);
}
