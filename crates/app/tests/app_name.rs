fn root_file(rel: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn packaging(rel: &str) -> String {
    root_file(&format!("packaging/{rel}"))
}

fn plist_value(plist: &str, key: &str) -> Option<String> {
    let after = plist.split(&format!("<key>{key}</key>")).nth(1)?;
    let open = after.find("<string>")? + "<string>".len();
    let close = after.find("</string>")?;
    Some(after.get(open..close)?.to_string())
}

fn spelled_as_before(text: &str) -> bool {
    text.match_indices("ZIKARON").any(|(at, w)| !text[at + w.len()..].starts_with(['_', '-']))
}

#[test]
fn the_name_the_system_shows_is_the_apps_name() {
    let name = app::app_name::APP_NAME;
    let plist = packaging("macos/Info.plist");
    assert_eq!(plist_value(&plist, "CFBundleName").as_deref(), Some(name), "macOS CFBundleName");
    assert_eq!(plist_value(&plist, "CFBundleDisplayName").as_deref(), Some(name), "macOS CFBundleDisplayName");
    let desktop = packaging("linux/zikaron-desk.desktop");
    let entry: Vec<&str> = desktop.lines().filter_map(|l| l.strip_prefix("Name=")).collect();
    assert_eq!(entry, [name], "Linux desktop entry Name");
    assert_eq!(app::lang::t(app::lang::Key::AppName), name, "the window's own name");
}

#[test]
fn the_packages_and_the_flake_carry_the_apps_name() {
    let name = app::app_name::APP_NAME;
    let control = packaging("linux/control");
    let described: Vec<&str> = control.lines().filter_map(|l| l.strip_prefix("Description: ")).collect();
    assert_eq!(described.len(), 1, "packaging/linux/control has one Description");
    assert!(described[0].starts_with(&format!("{name} ")), "packaging/linux/control Description: {}", described[0]);
    let flake = root_file("flake.nix");
    let flake_names: Vec<&str> = flake.lines().filter_map(|l| l.trim().strip_prefix("description = \"")).map(|r| r.trim_end_matches("\";")).collect();
    assert_eq!(flake_names, [name, name], "flake.nix description, the flake's and the package's");
    let mac = packaging("macos/build.sh");
    let bundles: Vec<&str> = mac.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')).filter(|w| w.ends_with(".app")).collect();
    assert!(bundles.len() >= 4, "packaging/macos/build.sh names its bundle: {bundles:?}");
    for b in &bundles {
        assert_eq!(*b, format!("{name}.app"), "packaging/macos/build.sh bundle name");
    }
    assert!(mac.contains(&format!("-volname \"{name} $VERSION\"")), "packaging/macos/build.sh disk image volume name");
    for (file, text) in [("packaging/macos/build.sh", &mac), ("packaging/linux/control", &control), ("flake.nix", &flake)] {
        assert!(!spelled_as_before(text), "{file} still spells the name as before");
    }
}

#[test]
fn the_third_party_list_is_headed_by_the_apps_name() {
    let name = app::app_name::APP_NAME;
    let list = root_file("THIRD-PARTY-LICENSES.txt");
    let head = list.splitn(3, "\n\n").take(2).collect::<Vec<_>>().join("\n\n");
    assert!(head.starts_with(&format!("{name} ")) && head.lines().next().is_some_and(|l| l.contains("third-party licenses")), "THIRD-PARTY-LICENSES.txt list head: {head}");
    assert!(head.matches(name).count() >= 3, "THIRD-PARTY-LICENSES.txt list head names the app each time by its name: {head}");
    assert!(!spelled_as_before(&head), "THIRD-PARTY-LICENSES.txt list head still spells the name as before");
}

#[test]
fn the_sentences_that_name_the_app_say_its_name() {
    use app::lang::Key;
    use zikaron_cli::out::Said;
    let name = app::app_name::APP_NAME;
    for s in [Said::Sealed, Said::Adopted] {
        let (zh, en) = s.words();
        assert!(zh.contains(name) && en.contains(name), "the command line's {s:?}: {zh} / {en}");
    }
    for s in Said::ALL {
        let (zh, en) = s.words();
        assert!(!spelled_as_before(zh) && !spelled_as_before(en), "the command line's {s:?}: {zh} / {en}");
    }
    for k in [Key::SaidNoWindowFailed, Key::SaidNoWindowArgs, Key::FaultWhatBackupNotOurs] {
        let (zh, en) = app::lang::both(k);
        assert!(zh.contains(name) && en.contains(name), "{k:?}: {zh} / {en}");
    }
    for (k, zh, en) in app::lang::TABLE {
        assert!(!spelled_as_before(zh) && !spelled_as_before(en), "{k:?}: {zh} / {en}");
    }
    for k in app::fault::Known::ALL {
        let (zh, en) = app::fault::translate(k);
        assert!(!spelled_as_before(zh) && !spelled_as_before(en), "{k:?}: {zh} / {en}");
    }
}
