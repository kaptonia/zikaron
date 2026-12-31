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
    u::pick(format!("[{}]", rows.join(",")).as_bytes(), (0, 2, 2, 0), false, &name)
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
    assert_eq!(version_of(&pick(&[full("0.2.3"), full("0.10.0"), full("0.2.2")])), Some((0, 10, 0, 0)), "the highest, by number not by text");
    assert_eq!(pick(&[release("v0.2.3", &["ZIKARON-0.2.3-macos-arm64.dmg", "z.zkit"], false, false)]), Some(Listed::Current), "no sums");
    assert_eq!(pick(&[release("v0.2.3", &["ZIKARON-0.2.3-macos-arm64.dmg", u::SUMS], false, false)]), Some(Listed::Current), "no record package");
    assert_eq!(pick(&[release("v0.2.3", &["ZIKARON-0.2.3-macos-arm64.dmg", u::SUMS, "a.zkit", "b.zkit"], false, false)]), Some(Listed::Current), "two record packages");
    assert_eq!(pick(&[release("v0.2.3", &["ZIKARON-0.2.3-windows-x86_64.zip", u::SUMS, "z.zkit"], false, false)]), Some(Listed::NoPackage((0, 2, 3, 0))), "no package for this machine");
    assert_eq!(pick(&[full("0.2.3"), release("v0.2.4", &["ZIKARON-0.2.4-windows-x86_64.zip", u::SUMS, "z.zkit"], false, false)]), Some(Listed::NoPackage((0, 2, 4, 0))), "a higher release lacks this machine's package");
    assert_eq!(pick(&[release("0.2.3", &["ZIKARON-0.2.3-macos-arm64.dmg", u::SUMS, "z.zkit"], false, false), release("v0.2.3.1", &[], false, false)]), Some(Listed::Current), "tags not of the form");
    assert_eq!(u::pick(b"{\"message\":\"rate limited\"}", (0, 2, 2, 0), false, &name), None, "an answer not a list");
    let Some(Listed::Newer(r)) = pick(&[full("0.2.3")]) else { panic!("found") };
    assert_eq!((r.published.as_str(), r.package.name.as_str(), r.kit.as_ref().map(|k| k.name.as_str())), ("2026-12-20", "ZIKARON-0.2.3-macos-arm64.dmg", Some("zikaron-0.2.3.zkit")));
}

#[test]
fn versions_read_three_numbers_or_a_small_versions_four_and_nothing_else() {
    assert_eq!(u::version_of("0.2.3"), Some((0, 2, 3, 0)));
    assert_eq!(u::version_of("999999999.0.0"), Some((999_999_999, 0, 0, 0)));
    for bad in ["", "0.2", "0.2.x", "1000000000.0.0", "0..3", "-1.2.3", "+1.2.3", " 0.2.3"] {
        assert_eq!(u::version_of(bad), None, "{bad:?}");
    }
    assert_eq!(u::tag_version("v0.2.3"), Some((0, 2, 3, 0)));
    assert_eq!(u::tag_version("0.2.3"), None);
}

#[test]
fn each_machine_takes_its_one_package_form() {
    let v = (0, 2, 3, 0);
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
    let of = |rows: &[String], name: &dyn Fn(u::Version) -> Option<String>| u::pick(format!("[{}]", rows.join(",")).as_bytes(), (0, 2, 2, 0), false, name);
    assert_eq!(of(std::slice::from_ref(&zip_only), &installed), Some(Listed::NoPackage((0, 2, 3, 0))), "never the archive in its place");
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
    let k = u::Kept { checked: 7, version: Some((0, 2, 3, 0)), package: Some("p.dmg".into()), digest: Some("0x01".into()), verified: true, block: Some(9), summed: false };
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
    u::write_kept(dir, &u::Kept { checked: 5, version: Some(v), package: Some("p.dmg".into()), digest: Some(d.clone()), verified, block: verified.then_some(12), summed: false }).expect("kept");
    d
}

#[test]
fn a_restart_restores_only_a_verified_higher_package_whose_digest_still_matches() {
    let dir = tmp("restore");
    let d = laid(&dir, b"package", (0, 2, 3, 0), true);
    let (k, ready) = u::restore(&dir, (0, 2, 2, 0));
    assert_eq!(ready, Some(Phase::Ready(u::Ready { version: (0, 2, 3, 0), path: dir.join("p.dmg"), digest: d, block: 12 })));
    assert_eq!(k.checked, 5);
    assert!(!dir.join("stray.part").exists(), "strays go");
    for (tag, here, verified, bend) in [("reached", (0, 2, 3, 0), true, false), ("unverified", (0, 2, 2, 0), false, false), ("bent", (0, 2, 2, 0), true, true)] {
        let dir = tmp(tag);
        let _ = laid(&dir, b"package", (0, 2, 3, 0), verified);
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
    let d = laid(&dir, b"package", (0, 2, 3, 0), true);
    let r = u::Ready { version: (0, 2, 3, 0), path: dir.join("p.dmg"), digest: d, block: 12 };
    assert_eq!(u::open_checked(&r, &|_, _| true), u::Did::Opened);
    assert_eq!(u::open_checked(&r, &|_, _| false), u::Did::Nothing, "the system could not open it");
    std::fs::write(&r.path, b"swapped").expect("swap");
    let opened = std::cell::Cell::new(false);
    assert_eq!(u::open_checked(&r, &|_, _| { opened.set(true); true }), u::Did::Unmatched((0, 2, 3, 0)));
    assert!(!opened.get(), "a changed package is never opened");
}

#[test]
fn the_package_is_opened_as_its_own_form() {
    let dir = tmp("forms");
    for (name, form) in [("ZIKARON-0.2.3-windows-x86_64.msi", u::Form::Msi), ("ZIKARON-0.2.3-windows-x86_64.zip", u::Form::Zip), ("ZIKARON-0.2.3-macos-arm64.dmg", u::Form::Dmg)] {
        std::fs::write(dir.join(name), b"package").expect("package");
        let r = u::Ready { version: (0, 2, 3, 0), path: dir.join(name), digest: u::digest_of_file(&dir.join(name)).expect("digest"), block: 12 };
        let seen = std::cell::Cell::new(None);
        assert_eq!(u::open_checked(&r, &|_, f| { seen.set(f); true }), u::Did::Opened);
        assert_eq!(seen.get(), Some(form), "{name}");
    }
}

fn rel(v: u::Version) -> Release {
    let a = |n: &str| u::Asset { name: n.into(), url: format!("https://h.test/{n}"), size: 1 };
    Release { version: v, published: "2026-12-20".into(), package: a("p.dmg"), sums: a(u::SUMS), kit: Some(a("k.zkit")) }
}

#[test]
fn a_found_release_is_told_once_a_run_or_fetched_when_downloading_is_on() {
    let mut st = u::State::default();
    let found = Landed::Checked { at: 1, got: Checked::Listed(Listed::Newer(rel((0, 2, 3, 0)))) };
    assert_eq!(st.landed(&found, false), None);
    assert_eq!(st.say.take(), Some(Say::CanUpdate((0, 2, 3, 0))));
    assert_eq!(st.landed(&found, false), None);
    assert_eq!(st.say.take(), None, "once a run");
    assert_eq!(st.landed(&found, true), Some(rel((0, 2, 3, 0))), "downloading on: fetched");
    let ready = u::Ready { version: (0, 2, 3, 0), path: "p".into(), digest: "0x".into(), block: 3 };
    let _ = st.landed(&Landed::Fetched { release: rel((0, 2, 3, 0)), got: Fetched::Ready(ready.clone()) }, false);
    assert_eq!((st.phase.clone(), st.say.take()), (Phase::Ready(ready.clone()), Some(Say::Ready((0, 2, 3, 0)))));
    assert_eq!(st.landed(&found, true), None, "the same version already downloaded is not fetched again");
    let _ = st.landed(&Landed::Checked { at: 2, got: Checked::Unreached("down".into()) }, false);
    assert_eq!(st.phase, Phase::Ready(ready), "a later miss keeps the downloaded package");
    for (got, want) in [
        (Fetched::SumsFailed, Phase::Failed { release: rel((0, 2, 4, 0)), sums: true }),
        (Fetched::ChainFailed("otherDigest"), Phase::Failed { release: rel((0, 2, 4, 0)), sums: false }),
        (Fetched::Unverified("no node".into()), Phase::Unverified(rel((0, 2, 4, 0)))),
        (Fetched::Cancelled, Phase::Found(rel((0, 2, 4, 0)))),
        (Fetched::Unreached("cut".into()), Phase::Unreached),
    ] {
        let _ = st.landed(&Landed::Fetched { release: rel((0, 2, 4, 0)), got }, false);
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
    let own = u::version_of(app::about::version()).expect("this build's version");
    u::set_here(None);
    assert_eq!(u::here(), own, "nothing set: this build's own");
    u::set_here(Some((0, 2, 2, 0)));
    assert_eq!(u::here(), (0, 2, 2, 0), "set: the one set");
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
    let r = u::Ready { version: (0, 2, 3, 0), path: dir.join(name), digest: u::digest_of_file(&dir.join(name)).expect("digest"), block: 12 };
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

fn read(s: &str) -> u::Version {
    u::version_of(s).unwrap_or_else(|| panic!("{s} is a version"))
}

#[test]
fn a_fourth_number_orders_above_its_three_and_below_the_next_and_is_said_as_written() {
    let rising = ["0.2.4", "0.2.4.1", "0.2.4.2", "0.2.4.10", "0.2.4.999999999", "0.2.5", "0.2.5.1", "0.10.0", "1.0.0"];
    for w in rising.windows(2) {
        assert!(read(w[0]) < read(w[1]), "{} < {}", w[0], w[1]);
    }
    for s in rising {
        assert_eq!(u::shown(read(s)), s);
        assert_eq!(u::tag_version(&format!("v{s}")), Some(read(s)));
    }
    for bad in ["0.2.4.", "0.2.4.x", "0.2.4.1.1", "0.2.4.+1", "0.2.4.1000000000", "0.2.4.0"] {
        assert_eq!(u::version_of(bad), None, "{bad:?}");
    }
}

#[test]
fn a_small_versions_packages_carry_its_fourth_number() {
    let of = |os: &str, arch: &str, appimage: bool, installed: bool| u::name_for(read("0.2.4.1"), os, arch, appimage, installed);
    assert_eq!(of("macos", "aarch64", false, false).as_deref(), Some("ZIKARON-0.2.4.1-macos-arm64.dmg"));
    assert_eq!(of("linux", "x86_64", false, false).as_deref(), Some("zikaron-desk_0.2.4.1_amd64.deb"));
    assert_eq!(of("linux", "x86_64", true, false).as_deref(), Some("ZIKARON-0.2.4.1-x86_64.AppImage"));
    assert_eq!(of("windows", "x86_64", false, false).as_deref(), Some("ZIKARON-0.2.4.1-windows-x86_64.zip"));
    assert_eq!(of("windows", "x86_64", false, true).as_deref(), Some("ZIKARON-0.2.4.1-windows-x86_64.msi"));
    let dir = tmp("small-form");
    let at = dir.join("ZIKARON-0.2.4.1-windows-x86_64.msi");
    std::fs::write(&at, b"package").expect("package");
    let r = u::Ready { version: read("0.2.4.1"), path: at.clone(), digest: u::digest_of_file(&at).expect("digest"), block: 12 };
    let seen = std::cell::Cell::new(None);
    assert_eq!(u::open_checked(&r, &|_, f| { seen.set(f); true }), u::Did::Opened);
    assert_eq!(seen.get(), Some(u::Form::Msi));
}

#[test]
fn a_release_version_is_offered_releases_only_whatever_else_is_listed() {
    let dmg = |v: &str| format!("ZIKARON-{v}-macos-arm64.dmg");
    let whole = |v: &str, draft: bool, pre: bool| release(&format!("v{v}"), &[&dmg(v), u::SUMS, "z.zkit"], draft, pre);
    let forms: Vec<(&str, Vec<String>, &str)> = vec![
        ("a small version marked prerelease", vec![whole("0.2.4.1", false, true)], "current"),
        ("a small version of a later release marked prerelease", vec![whole("0.2.5.1", false, true)], "current"),
        ("a small version not marked, with nothing attached", vec![release("v0.2.4.1", &[], false, false)], "current"),
        ("a small version not marked, with no record package", vec![release("v0.2.4.1", &[&dmg("0.2.4.1"), u::SUMS], false, false)], "current"),
        ("a small version not marked, with every file", vec![whole("0.2.4.1", false, false)], "current"),
        ("a small version not marked, without this machine's package", vec![release("v0.2.5.1", &["other.bin", u::SUMS, "z.zkit"], false, false)], "current"),
        ("a fourth number of zero", vec![release("v0.2.5.0", &[&dmg("0.2.5"), u::SUMS, "z.zkit"], false, false)], "current"),
        ("a release beside a higher small version", vec![whole("0.2.5.1", false, false), whole("0.2.5", false, false)], "found 0.2.5"),
        ("a release without this machine's package", vec![release("v0.2.5", &["other.bin", u::SUMS, "z.zkit"], false, false)], "noPackage 0.2.5"),
        (
            "all of them at once",
            vec![
                whole("0.2.9", true, false),
                whole("0.2.8", false, true),
                whole("0.2.7.1", false, false),
                whole("0.2.7.2", false, true),
                release("v0.2.7", &[&dmg("0.2.7"), "z.zkit"], false, false),
                release("v0.2.6", &[&dmg("0.2.6"), u::SUMS], false, false),
                whole("0.2.5", false, false),
                whole("0.2.4.1", false, true),
                whole("0.2.4", false, false),
            ],
            "found 0.2.5",
        ),
    ];
    for (form, rows, want) in forms {
        let got = match u::pick(format!("[{}]", rows.join(",")).as_bytes(), read("0.2.4"), false, &name) {
            Some(Listed::Newer(r)) => format!("found {}", u::shown(r.version)),
            Some(Listed::NoPackage(v)) => format!("noPackage {}", u::shown(v)),
            Some(Listed::Current) => "current".into(),
            None => "unread".into(),
        };
        assert_eq!(got, want, "{form}");
    }
}

#[test]
fn a_small_version_is_not_behind_the_release_it_grew_from() {
    assert_eq!(u::pick(format!("[{}]", full("0.2.4")).as_bytes(), read("0.2.4.1"), false, &name), Some(Listed::Current));
    let next = u::pick(format!("[{},{}]", full("0.2.4"), full("0.2.5")).as_bytes(), read("0.2.4.1"), false, &name);
    assert_eq!(version_of(&next), Some(read("0.2.5")));
}

#[test]
fn this_build_says_the_version_its_manifest_and_its_small_number_make() {
    let small = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../zikaron-os/small-version")).expect("the small number's one place");
    let want = match small.trim() {
        "0" => env!("CARGO_PKG_VERSION").to_string(),
        n => format!("{}.{n}", env!("CARGO_PKG_VERSION")),
    };
    let said = app::about::Facts::now().version;
    assert_eq!(said.rsplit(' ').next(), Some(want.as_str()), "the about window");
    assert_eq!(u::version_of(&want).map(u::shown).as_deref(), Some(want.as_str()), "the updater reads it");
}

fn small_rel(v: u::Version) -> Release {
    Release { kit: None, ..rel(v) }
}

#[test]
fn the_switch_decides_whether_small_versions_are_offered_on_a_release_and_on_a_small_version_alike() {
    let dmg = |v: &str| format!("ZIKARON-{v}-macos-arm64.dmg");
    let whole = |v: &str, draft: bool, pre: bool| release(&format!("v{v}"), &[&dmg(v), u::SUMS, "z.zkit"], draft, pre);
    let small = |v: &str| release(&format!("v{v}"), &[&dmg(v), u::SUMS], false, true);
    let everything = vec![
        whole("0.2.9.1", true, true),
        whole("0.2.8", false, true),
        whole("0.2.7.1", false, false),
        release("v0.2.6.3", &["other.bin", u::SUMS], false, true),
        release("v0.2.6.2", &[&dmg("0.2.6.2")], false, true),
        small("0.2.6.1"),
        release("v0.2.6", &[&dmg("0.2.6"), u::SUMS], false, false),
        whole("0.2.5", false, false),
        small("0.2.4.2"),
        small("0.2.4.1"),
        whole("0.2.4", false, false),
    ];
    let forms: Vec<(&str, Vec<String>, &str, &str, &str, &str)> = vec![
        ("everything at once", everything, "0.2.5", "0.2.6.1", "0.2.5", "0.2.6.1"),
        ("small versions of this release only", vec![small("0.2.4.2"), small("0.2.4.1"), whole("0.2.4", false, false)], "current", "0.2.4.2", "current", "0.2.4.2"),
        ("a release above the highest small version", vec![small("0.2.4.2"), whole("0.2.5", false, false)], "0.2.5", "0.2.5", "0.2.5", "0.2.5"),
        ("a release without its record package", vec![release("v0.2.5", &[&dmg("0.2.5"), u::SUMS], false, false)], "current", "current", "current", "current"),
        ("a small version without this machine's package beside a release", vec![release("v0.2.5.1", &["other.bin", u::SUMS], false, true), whole("0.2.5", false, false)], "0.2.5", "0.2.5", "0.2.5", "0.2.5"),
    ];
    for (form, rows, release_off, release_on, small_off, small_on) in forms {
        let listing = format!("[{}]", rows.join(","));
        for (here, takes, want) in [("0.2.4", false, release_off), ("0.2.4", true, release_on), ("0.2.4.1", false, small_off), ("0.2.4.1", true, small_on)] {
            let got = u::pick(listing.as_bytes(), read(here), takes, &name);
            let said = match &got {
                Some(Listed::Newer(r)) => u::shown(r.version),
                Some(Listed::Current) => "current".into(),
                other => format!("{other:?}"),
            };
            assert_eq!(said, want, "{form}: running {here}, the switch {takes}");
            if let Some(Listed::Newer(r)) = got {
                assert_eq!(r.on_chain(), !u::small(r.version), "{form}: a release is held to its record package, a small version to its checksum alone");
            }
        }
    }
}

#[test]
fn a_small_version_is_never_downloaded_by_itself_and_never_said_to_be_verified() {
    let mut st = u::State::default();
    let v = read("0.2.4.2");
    let found = Landed::Checked { at: 1, got: Checked::Listed(Listed::Newer(small_rel(v))) };
    assert_eq!(st.landed(&found, true), None, "downloading automatically on: still left to the user");
    assert_eq!((st.phase.clone(), st.say.take()), (Phase::Found(small_rel(v)), Some(Say::CanUpdate(v))));
    let got = u::Summed { version: v, path: "p".into(), digest: "0x".into() };
    let _ = st.landed(&Landed::Fetched { release: small_rel(v), got: Fetched::Summed(got.clone()) }, true);
    assert_eq!((st.phase.clone(), st.say.take()), (Phase::Summed(got.clone()), Some(Say::Summed(v))));
    assert_eq!(st.landed(&found, true), None);
    assert_eq!(st.phase, Phase::Summed(got.clone()), "already downloaded");
    let _ = st.landed(&Landed::Checked { at: 2, got: Checked::Unreached("down".into()) }, true);
    assert_eq!(st.phase, Phase::Summed(got), "a later miss keeps it");
}

#[test]
fn a_package_held_to_its_checksum_only_comes_back_as_that_after_a_restart() {
    let put = |tag: &str, v: &str, k: u::Kept| {
        let dir = tmp(tag);
        std::fs::write(dir.join("p.dmg"), b"package").expect("package");
        let digest = u::digest_of_file(&dir.join("p.dmg")).expect("digest");
        u::write_kept(&dir, &u::Kept { checked: 5, version: Some(read(v)), package: Some("p.dmg".into()), digest: Some(digest.clone()), ..k }).expect("kept");
        (dir, digest)
    };
    let summed = || u::Kept { summed: true, ..u::Kept::default() };
    let (dir, digest) = put("summed", "0.2.4.2", summed());
    assert_eq!(u::restore(&dir, read("0.2.4")).1, Some(Phase::Summed(u::Summed { version: read("0.2.4.2"), path: dir.join("p.dmg"), digest })));
    assert!(dir.join("p.dmg").exists());
    std::fs::write(dir.join("p.dmg"), b"packagf").expect("bent");
    assert_eq!(u::restore(&dir, read("0.2.4")).1, None, "changed since");
    for (tag, v, here) in [("summed-reached", "0.2.4.2", "0.2.4.2"), ("summed-passed", "0.2.4.2", "0.2.5"), ("summed-release", "0.2.5", "0.2.4")] {
        let (dir, _) = put(tag, v, summed());
        assert_eq!(u::restore(&dir, read(here)).1, None, "{tag}");
        assert!(!dir.join("p.dmg").exists(), "{tag}: the package goes");
    }
    let plain = u::kept_bytes(&u::Kept { checked: 5, version: Some(read("0.2.5")), verified: true, block: Some(3), ..u::Kept::default() });
    assert!(!String::from_utf8_lossy(&plain).contains("summed"), "a release's state is written as it was");
}

#[test]
fn turning_the_switch_puts_away_what_the_other_line_answered() {
    let v = read("0.2.4.2");
    let full_v = read("0.2.5");
    let got = || u::Summed { version: v, path: "p".into(), digest: "0x".into() };
    let with = |phase: Phase| {
        let mut st = u::State::default();
        st.phase = phase;
        st.checked_run = true;
        st
    };
    for (phase, sweeps) in [(Phase::Found(small_rel(v)), false), (Phase::Failed { release: small_rel(v), sums: true }, false), (Phase::Summed(got()), true)] {
        let mut st = with(phase.clone());
        st.say = Some(Say::CanUpdate(v));
        st.relined(false, false);
        assert_eq!((st.phase.clone(), st.sweep, st.say, st.checked_run), (Phase::Unknown, sweeps, None, false), "{phase:?}: off, a small version is not offered and the next check is due");
    }
    for phase in [Phase::Found(rel(full_v)), Phase::Current, Phase::Unreached] {
        let mut st = with(phase.clone());
        st.say = Some(Say::CanUpdate(full_v));
        st.relined(false, false);
        assert_eq!((st.phase.clone(), st.say), (phase, Some(Say::CanUpdate(full_v))), "off, what a release answered stands");
    }
    let mut st = with(Phase::Current);
    st.relined(true, false);
    assert_eq!(st.phase, Phase::Unknown, "on, up to date was said of releases alone");

    let mut st = with(Phase::Current);
    st.relined(true, true);
    assert_eq!(st.landed(&Landed::Checked { at: 1, got: Checked::Listed(Listed::Current) }, false), None);
    assert_eq!((st.phase.clone(), st.checked_run), (Phase::Unknown, false), "a check begun before the turn answers the other question");
    let _ = st.landed(&Landed::Checked { at: 2, got: Checked::Listed(Listed::Current) }, false);
    assert_eq!((st.phase, st.checked_run), (Phase::Current, true), "the next one counts");

    let mut st = with(Phase::Fetching(small_rel(v)));
    let stop = st.fresh_stop();
    st.relined(false, false);
    assert!(stop.load(std::sync::atomic::Ordering::SeqCst), "a small version on its way is stopped");
    let _ = st.landed(&Landed::Fetched { release: small_rel(v), got: Fetched::Summed(got()) }, false);
    assert_eq!((st.phase, st.sweep, st.say), (Phase::Unknown, true, None), "and put away though it had already arrived");
}

#[test]
fn the_switch_has_three_states_and_only_a_choice_is_written() {
    use app::machine::{from_bytes, to_bytes, Machine};
    let untouched = to_bytes(&Machine::default()).expect("written");
    assert!(!String::from_utf8_lossy(&untouched).contains("update_small"), "untouched: nothing written, a file of an earlier version reads the same");
    for on in [true, false] {
        let mut m = from_bytes(&untouched).expect("read");
        assert_eq!(m.update_small, None);
        m.update_small = Some(on);
        let back = from_bytes(&to_bytes(&m).expect("written")).expect("read");
        assert_eq!((back.update_small, back.takes_small()), (Some(on), on), "a choice is read back as made, whichever version runs");
    }
    let mut on = Machine::default();
    on.update_small = Some(true);
    let bent = String::from_utf8(to_bytes(&on).expect("written")).expect("text").replace("\"update_small\":true", "\"update_small\":1");
    assert!(from_bytes(bent.as_bytes()).is_err(), "another shape is refused");
}

#[test]
fn a_package_whose_name_says_preview_or_stable_after_its_version_is_this_machines_too() {
    let here = (0, 2, 4, 1);
    let sums_and_kit = [u::SUMS, "z.zkit"];
    let found = |v: &str, names: &[&str], pre: bool, name_for: &dyn Fn(u::Version) -> Option<String>| {
        let all: Vec<&str> = names.iter().chain(&sums_and_kit).copied().collect();
        match u::pick(format!("[{}]", release(&format!("v{v}"), &all, false, pre)).as_bytes(), here, true, name_for) {
            Some(Listed::Newer(r)) => (r.package.name.clone(), r.package.url.clone(), r.on_chain()),
            other => panic!("{names:?}: {other:?}; victim: one whose app sees a new release and says there is no package for this machine"),
        }
    };
    let forms: [(&str, &str, bool, bool, &str, &str); 6] = [
        ("macos", "aarch64", false, false, "ZIKARON-", "-macos-arm64.dmg"),
        ("linux", "x86_64", true, false, "ZIKARON-", "-x86_64.AppImage"),
        ("linux", "x86_64", false, false, "zikaron-desk_", "_amd64.deb"),
        ("windows", "x86_64", false, true, "ZIKARON-", "-windows-x86_64.msi"),
        ("windows", "x86_64", false, false, "ZIKARON-", "-windows-x86_64.zip"),
        ("macos", "aarch64", false, false, "ZIKARON-", "-macos-arm64.dmg"),
    ];
    for (os, arch, appimage, installed, head, tail) in forms {
        let ours = |v: u::Version| u::name_for(v, os, arch, appimage, installed);
        for (v, pre, own, other) in [("0.2.4.2", true, "-preview", "-stable"), ("0.2.5", false, "-stable", "-preview")] {
            let of = |word: &str| format!("{head}{v}{word}{tail}");
            let (plain, worded, crossed) = (of(""), of(own), of(other));
            for (names, want) in [
                (vec![&plain], &plain),
                (vec![&worded], &worded),
                (vec![&crossed], &crossed),
                (vec![&plain, &worded], &worded),
                (vec![&worded, &plain], &worded),
                (vec![&crossed, &worded, &plain], &worded),
                (vec![&crossed, &plain], &crossed),
            ] {
                let names: Vec<&str> = names.into_iter().map(String::as_str).collect();
                let (name, url, on_chain) = found(v, &names, pre, &ours);
                assert_eq!((&name, url), (want, format!("https://h.test/{want}")), "{names:?}");
                assert_eq!(on_chain, !pre, "{names:?}: the word in a name does not say which kind a release is; its version does");
            }
            let near = [of("-beta"), of("-Preview"), format!("{head}{v}-preview-preview{tail}"), format!("{head}{v}.preview{tail}"), format!("{head}0.2.9-preview{tail}")];
            let near: Vec<&str> = near.iter().map(String::as_str).chain(sums_and_kit).collect();
            let got = u::pick(format!("[{}]", release(&format!("v{v}"), &near, false, pre)).as_bytes(), here, true, &ours);
            assert!(!matches!(got, Some(Listed::Newer(_))), "{near:?}: no other word is taken: {got:?}");
        }
    }
    let line = |n: &str, d: &str| format!("{}  {n}\n", d.repeat(32));
    let sums = [line("ZIKARON-0.2.4.2-macos-arm64.dmg", "aa"), line("ZIKARON-0.2.4.2-preview-macos-arm64.dmg", "bb")].concat();
    assert_eq!(u::sums_line(sums.as_bytes(), "ZIKARON-0.2.4.2-preview-macos-arm64.dmg").map(|d| d.trim_start_matches("0x").to_string()), Some("bb".repeat(32)), "the sums are read by the name taken");
    let dir = tmp("worded-form");
    for (file, form) in [("ZIKARON-0.2.4.2-preview-windows-x86_64.msi", u::Form::Msi), ("ZIKARON-0.2.5.1-preview-android-arm64.apk", u::Form::Apk), ("zikaron-desk_0.2.5-stable_amd64.deb", u::Form::Deb), ("ZIKARON-0.2.5-stable-x86_64.AppImage", u::Form::AppImage)] {
        let at = dir.join(file);
        std::fs::write(&at, b"package").expect("package");
        let r = u::Ready { version: read("0.2.5"), path: at.clone(), digest: u::digest_of_file(&at).expect("digest"), block: 12 };
        let seen = std::cell::Cell::new(None);
        assert_eq!(u::open_checked(&r, &|_, f| { seen.set(f); true }), u::Did::Opened);
        assert_eq!(seen.get(), Some(form), "{file}: opened as what it is; victim: one whose downloaded installer opens as an unknown file");
    }
}

#[test]
fn a_phone_takes_its_own_package_and_no_other() {
    assert_eq!(u::name_for((0, 2, 6, 0), "android", "aarch64", false, false).as_deref(), Some("ZIKARON-0.2.6-android-arm64.apk"));
    assert_eq!(u::name_for((0, 2, 6, 0), "android", "x86_64", false, false), None, "victim: one offered a package that cannot run on the phone");
}
