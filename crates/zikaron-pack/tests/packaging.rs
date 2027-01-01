use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

const SCRIPTS: [&str; 3] = ["packaging/linux/build.sh", "packaging/linux/cross-build.sh", "packaging/macos/build.sh"];

#[test]
fn the_path_mappings_are_spelled_in_one_place() {
    let mut spelled = Vec::new();
    for dir in ["packaging/linux", "packaging/macos", ".github/workflows"] {
        for e in std::fs::read_dir(root().join(dir)).expect("folder").flatten() {
            let text = std::fs::read_to_string(e.path()).unwrap_or_default();
            if text.contains("--remap-path-prefix") {
                spelled.push(e.path().display().to_string());
            }
        }
    }
    assert!(spelled.is_empty(), "path mappings spelled outside the one table: {spelled:?}");
    for s in SCRIPTS {
        assert!(read(s).contains("rustflags --target-dir"), "{s} takes the flags from the one table");
    }
    assert!(read(".github/workflows/test.yml").contains("zikaron-pack rustflags --target-dir"), "the CI step too");
}

#[test]
fn the_appimage_is_made_of_the_pinned_runtime_only() {
    for s in ["packaging/linux/build.sh", "packaging/linux/cross-build.sh"] {
        let text = read(s);
        let code: String = text.lines().filter(|l| !l.trim_start().starts_with('#')).collect::<Vec<_>>().join("\n");
        assert!(!code.contains("appimagetool"), "{s} runs no appimagetool");
        assert!(code.contains("appimage-runtime \"$RUNTIME\" --arch"), "{s} checks the runtime against its architecture's pin");
        assert!(code.contains("appimage-runtime --url --arch") && !text.contains("releases/download"), "{s} fetches it from where the pin says, spelling no address of its own");
        assert!(code.contains("appimage-runtime --cut \"$WORK/released.AppImage\" --arch") && code.matches("released.AppImage").count() == 2, "{s} cuts the runtime off the fetched AppImage, and does nothing else with it");
        assert!(code.contains("mksquashfs") && code.contains("cat \"$RUNTIME\" \"$WORK/image.squashfs\""), "{s} lays the image after the runtime");
    }
}

#[test]
fn every_package_is_named_by_the_version_the_packaging_tool_says() {
    let manifest = read("crates/app/Cargo.toml");
    let three = manifest.lines().find_map(|l| l.strip_prefix("version = \"").and_then(|r| r.strip_suffix('"'))).expect("a version");
    let small = read("crates/zikaron-os/small-version");
    let whole = if small.trim() == "0" { three.to_string() } else { format!("{three}.{}", small.trim()) };
    assert_eq!(zikaron_pack::windows::version(&root()), Ok(whole.clone()));
    let said = std::process::Command::new(env!("CARGO_BIN_EXE_zikaron-pack")).arg("version").output().expect("the packaging tool starts");
    assert_eq!((said.status.code(), String::from_utf8_lossy(&said.stdout).into_owned()), (Some(0), format!("{whole}\n")));
    for s in SCRIPTS.iter().chain(&["packaging/linux/build-server.sh"]) {
        let text = read(s);
        let code: Vec<&str> = text.lines().filter(|l| !l.trim_start().starts_with('#')).collect();
        let at = |w: &str| code.iter().position(|l| l.contains(w));
        let said = at("VERSION=\"$(\"$PACK\" version)\"").unwrap_or_else(|| panic!("{s} asks the packaging tool for the version"));
        assert!(at("cargo build --release --locked -p zikaron-pack").is_some_and(|b| b < said), "{s} builds the tool before it asks");
        assert_eq!(code.iter().position(|l| l.contains("$VERSION") || l.contains("${VERSION}")).filter(|u| *u < said), None, "{s} uses the version only once it is said");
        assert_eq!(code.iter().filter(|l| l.contains("VERSION=")).count(), 1, "{s} takes the version from nowhere else");
    }
}

fn sources(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("folder").flatten() {
        let p = e.path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[path = "../../app/tests/support/without_test_items.rs"]
mod left_out;

#[test]
fn no_program_says_its_manifests_three_numbers_for_its_version() {
    let mut files = Vec::new();
    for e in std::fs::read_dir(root().join("crates")).expect("crates").flatten() {
        let build = e.path().join("build.rs");
        files.extend(build.is_file().then_some(build));
        let src = e.path().join("src");
        if src.is_dir() {
            sources(&src, &mut files);
        }
    }
    let mut asked = 0;
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        let shipped = left_out::without_test_items(&text);
        asked += shipped.matches("CARGO_PKG_VERSION").count();
        assert_eq!(shipped.matches("CARGO_PKG_VERSION").count(), shipped.matches("version::of(env!(\"CARGO_PKG_VERSION\"))").count(), "{}: the small number is left out", f.display());
    }
    assert!(asked >= 2, "the window's and the command line's version are read");
}

#[test]
fn the_app_laid_out_alone_is_left_before_anything_signs_and_an_app_given_is_not_built() {
    let text = read("packaging/macos/build.sh");
    let code: String = text.lines().filter(|l| !l.trim_start().starts_with('#')).collect::<Vec<_>>().join("\n");
    let at = |what: &str| code.find(what).unwrap_or_else(|| panic!("{what}"));
    let last = at("  echo \"laid out, not signed: $DIST/Zikaron.app\"\n  exit 0\nfi\n");
    assert!(at("if [ \"$APP_ONLY\" = yes ]; then\n  rm -rf") < last && last < at("codesign "), "--app-only ends before the first signature");
    assert!(at("if [ -z \"$FROM\" ]; then") < at("cargo build --release --locked -p app") && at("cargo build --release --locked -p app") < at("\nelse\n") && at("\nelse\n") < at("ditto --noextattr --noqtn \"$FROM\" \"$APP\""), "--from-app builds none of the app");
    assert!(at("[ \"$SAID\" = \"$VERSION\" ] || stop") < at("codesign "), "victim: one whose package of this version holds another version's app");
    for of in ["\"$FROM", "\"$APP"] {
        assert!(!code.lines().any(|l| l.trim_start().starts_with(of)) && !code.contains(&format!("$({of}")), "an app fetched from another machine is read, copied and signed, never run: {of}");
    }
}

#[test]
fn the_deb_is_summed_before_the_appimage_is_tried() {
    let text = read("packaging/linux/build.sh");
    let deb_sum = text.find("sha256sum \"$(basename \"$DEB\")\" >").expect("the .deb summed on its own");
    let deb = text.find("dpkg-deb --root-owner-group --build").expect("the .deb is built");
    let runtime = text.find("appimage-runtime \"$RUNTIME\" --arch").expect("the runtime is checked");
    assert!(deb < deb_sum && deb_sum < runtime, "summed after it is built and before the AppImage step");
    assert!(text.contains("set -euo pipefail"), "a refused step stops the build non-zero");
}

fn package_names() -> Vec<String> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(root().join("crates")).expect("crates").flatten() {
        let Ok(t) = std::fs::read_to_string(e.path().join("Cargo.toml")) else { continue };
        let package = t.split("[package]").nth(1).unwrap_or("");
        if let Some(n) = package.lines().find_map(|l| l.trim().strip_prefix("name = \"").and_then(|r| r.strip_suffix('"'))) {
            v.push(n.to_string());
        }
    }
    v
}

fn bin_names(manifest: &str) -> Vec<String> {
    manifest.split("[[bin]]").skip(1).filter_map(|b| b.lines().find_map(|l| l.trim().strip_prefix("name = \"").and_then(|r| r.strip_suffix('"')).map(str::to_string))).collect()
}

fn values_after<'a>(text: &'a str, flag: &str) -> Vec<&'a str> {
    text.split(flag).skip(1).filter_map(|r| r.split_whitespace().next()).map(|v| v.trim_matches(|c| c == '"' || c == '\\')).collect()
}

#[test]
fn the_flake_builds_from_what_the_tree_holds() {
    let flake = read("flake.nix");
    let tokens: Vec<&str> = flake.split(|c: char| c.is_whitespace() || c == '"' || c == ';' || c == '(' || c == ')').filter(|w| !w.is_empty()).collect();
    let mut named: Vec<String> = tokens.iter().filter_map(|w| w.strip_prefix("./")).map(str::to_string).collect();
    named.extend(tokens.iter().filter(|w| w.starts_with("packaging/") || w.starts_with("crates/") || **w == "LICENSE").map(|w| w.to_string()));
    for n in ["rust-toolchain.toml", "Cargo.lock", "crates/app/Cargo.toml", "packaging/linux/zikaron-desk.desktop", "LICENSE"] {
        assert!(named.iter().any(|x| x == n), "flake.nix reads {n}");
    }
    for n in &named {
        match n.split_once('*') {
            Some((dir, ext)) => {
                let d = root().join(dir.trim_end_matches('/'));
                let held = std::fs::read_dir(&d).map(|r| r.flatten().any(|e| e.file_name().to_string_lossy().ends_with(ext))).unwrap_or(false);
                assert!(held, "flake.nix reads {n}: nothing there");
            }
            None => assert!(root().join(n).exists(), "flake.nix reads {n}: not in the tree"),
        }
    }
    assert!(
        flake.contains("builtins.readFile ./crates/app/Cargo.toml") && flake.contains(".package.version") && !flake.contains("version = \""),
        "flake.nix takes the version from crates/app/Cargo.toml, writing none of its own"
    );
    assert!(
        flake.contains("small = nixpkgs.lib.fileContents ./crates/zikaron-os/small-version;") && flake.contains("version = three + (if small == \"0\" then \"\" else \".${small}\");"),
        "and the small number from its one place, left out of a release"
    );
    assert!(
        flake.contains("SOURCE_DATE_EPOCH = toString self.lastModified;"),
        "flake.nix gives the build the time of the source it builds, so the about page dates the build by it"
    );
    let packages = package_names();
    let built = values_after(&flake, "\"-p\"");
    let rooted = values_after(&flake, "--root");
    assert!(!built.is_empty() && !rooted.is_empty(), "flake.nix builds and lists packages");
    for p in built.iter().chain(&rooted) {
        assert!(packages.iter().any(|x| x == p), "flake.nix names package {p}: not in the workspace");
    }
    let kept = flake.split(") ;; *)").next().and_then(|h| h.rsplit(" in ").next()).expect("flake.nix keeps the shipped binaries by name");
    let mut bins: Vec<String> = Vec::new();
    for p in &built {
        let manifest = read(&format!("crates/{p}/Cargo.toml"));
        bins.extend(bin_names(&manifest));
    }
    for b in kept.split('|') {
        assert!(bins.iter().any(|x| x == b), "flake.nix keeps binary {b}: no package it builds makes it");
    }
    let deb = read("packaging/linux/cross-build.sh");
    assert_eq!(values_after(&flake, "--with"), values_after(&deb, "--with"), "flake.nix lists the fonts the Linux packages list");
    for doc in ["share/doc/zikaron-desk/copyright", "share/doc/zikaron-desk/THIRD-PARTY-LICENSES.txt"] {
        assert!(flake.contains(&format!("$out/{doc}")) && deb.contains(&format!("/usr/{doc}")), "flake.nix installs {doc} where the .deb does");
    }
}

fn jobs(workflow: &str) -> Vec<(String, String)> {
    let body = workflow.split("\njobs:\n").nth(1).expect("the workflow has jobs");
    let mut v: Vec<(String, String)> = Vec::new();
    for line in body.lines() {
        match line.strip_prefix("  ").and_then(|l| l.strip_suffix(':')).filter(|l| !l.starts_with(' ')) {
            Some(name) => v.push((name.to_string(), String::new())),
            None => {
                if let Some((_, b)) = v.last_mut() {
                    b.push_str(line);
                    b.push('\n');
                }
            }
        }
    }
    v
}

#[test]
fn the_workflow_tests_a_named_test_by_hand_and_whole_cells_otherwise() {
    let w = read(".github/workflows/test.yml");
    let jobs = jobs(&w);
    let job = |n: &str| jobs.iter().find(|(k, _)| k == n).map(|(_, b)| b.as_str()).unwrap_or_else(|| panic!("no job {n}"));
    assert!(w.contains("  workflow_dispatch:\n") && w.contains("options: [macos, linux, windows]"), "started by hand with a cell of three");
    for n in ["test", "web", "nix"] {
        assert!(job(n).contains("if: github.event_name != 'workflow_dispatch'"), "{n} runs on push and pull request, not by hand");
    }
    let one = job("one");
    assert!(one.contains("if: github.event_name == 'workflow_dispatch'"), "one runs only by hand");
    assert_eq!(jobs.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["test", "web", "nix", "one"]);
    let web = job("web");
    assert!(web.contains("working-directory: web\n") && web.contains("run: cargo test --workspace --locked --no-fail-fast --release\n"), "victim: a visitor whose web client broke while every public check was green");
    assert!(web.contains("run: rustup target add wasm32-unknown-unknown\n") && !web.contains("continue-on-error"), "and it builds it for a browser");
    let cells: Vec<(&str, &str)> = job("test").lines().filter_map(|l| l.trim().strip_prefix("- name: ")).zip(job("test").lines().filter_map(|l| l.trim().strip_prefix("os: "))).collect();
    assert_eq!(cells.len(), 3, "three cells");
    let runs_on = one.lines().find_map(|l| l.trim().strip_prefix("runs-on: ")).expect("one names its image");
    for (cell, os) in &cells {
        assert!(runs_on.contains(&format!("'{os}'")), "one runs {cell} on the cell's own image {os}");
    }
    for (cell, os) in &cells[..2] {
        assert!(runs_on.contains(&format!("inputs.cell == '{cell}' && '{os}'")), "one picks {os} for {cell}");
    }
    let only: Vec<&str> = w.lines().filter(|l| l.contains("inputs.only")).collect();
    assert_eq!(only, ["          ONLY: ${{ inputs.only }}"], "the arguments reach the shell only through the environment");
    assert!(one.contains("cargo test --locked --release \"${only[@]}\""), "one tests as the cells test, with the arguments as given");
    let nix = job("nix");
    let pin = nix.split("cachix/install-nix-action@").nth(1).and_then(|r| r.split_whitespace().next()).unwrap_or("");
    assert!(pin.len() == 40 && pin.chars().all(|c| c.is_ascii_hexdigit()), "the Nix install is pinned by commit: {pin}");
    assert!(nix.contains("continue-on-error: true") && nix.contains("nix build -L"), "nix builds the flake and is not required");
}

fn commit_pins(workflow: &str) -> Vec<(&str, &str)> {
    workflow.lines().filter_map(|l| l.trim().trim_start_matches("- ").strip_prefix("uses: ")).map(|u| u.split_whitespace().next().unwrap_or(u)).map(|u| u.split_once('@').unwrap_or((u, ""))).collect()
}

#[test]
fn the_preview_packaging_workflow_reads_only_and_starts_only_by_a_four_part_tag_or_by_hand() {
    let w = read(".github/workflows/package-preview.yml");
    let said: String = w.lines().filter(|l| !l.trim_start().starts_with('#')).collect::<Vec<_>>().join("\n");
    let on = said.split("\non:\n").nth(1).and_then(|r| r.split("\npermissions:").next()).expect("its triggers come before its permissions");
    let starts: Vec<&str> = on.lines().filter_map(|l| l.strip_prefix("  ").filter(|l| !l.starts_with(' '))).collect();
    assert_eq!(starts, ["push:", "workflow_dispatch:"], "no pull request starts it");
    let push: Vec<&str> = on.lines().filter_map(|l| l.strip_prefix("    ").filter(|l| !l.starts_with(' '))).collect();
    assert_eq!(push, ["tags: ['v[0-9]+.[0-9]+.[0-9]+.[0-9]+']", "inputs:"], "of pushes, four-part tags alone");
    assert_eq!(said.matches("permissions:").count(), 1, "one say on what the token may do");
    assert!(said.contains("\npermissions:\n  contents: read\n\n"), "and it may read");
    assert!(!said.contains("secrets.") && !said.contains("github.token") && !said.contains("GITHUB_TOKEN"), "no secret and no token is handed to a step");
    let windows = read(".github/workflows/package-windows.yml");
    let ours = "./.github/workflows/package-windows.yml";
    let pins: Vec<(&str, &str)> = commit_pins(&w).into_iter().chain(commit_pins(&windows)).filter(|(action, _)| *action != ours).collect();
    assert!(pins.len() >= 10);
    for (action, at) in pins {
        assert!(action.starts_with("actions/"), "{action}: GitHub's own actions only");
        assert!(at.len() == 40 && at.bytes().all(|b| b.is_ascii_hexdigit()), "{action} is pinned by commit: {at}");
    }
    assert!(said.matches("persist-credentials: false").count() == said.matches("uses: actions/checkout@").count(), "the token is not left in a checkout");
    let zig = said.lines().find_map(|l| l.trim().strip_prefix("ZIG_SHA256: ")).unwrap_or("");
    assert!(zig.len() == 64 && zig.bytes().all(|b| b.is_ascii_hexdigit()) && said.contains("sha256sum -c -"), "zig is checked against its digest: {zig}");
    let jobs = jobs(&w);
    assert_eq!(jobs.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["version", "linux", "macos", "windows", "source"]);
    for (name, body) in &jobs[1..] {
        assert!(body.contains("    needs: version\n"), "{name} waits for the version to be the one asked for");
    }
    for line in said.lines().filter(|l| l.contains("inputs.") || l.contains("github.ref_name")) {
        assert_eq!(line.trim(), "ASKED: ${{ github.event_name == 'push' && github.ref_name || inputs.version }}", "a name given from outside reaches the shell only through the environment");
    }
    for script in ["packaging/linux/cross-build.sh", "packaging/linux/build-server.sh", "packaging/linux/check-packages.sh"] {
        assert!(said.contains(&format!("run: {script}")) && root().join(script).is_file(), "{script} is run, and is in the tree");
    }
    assert!(!said.contains("packaging/linux/build.sh"), "built for glibc 2.31, not for the runner's own");
    assert!(said.contains(&format!("  windows:\n    needs: version\n    uses: {ours}\n")), "the Windows package is made as it is by hand");
    assert!(said.contains("run: packaging/macos/build.sh --app-only\n") && !said.contains("codesign") && !said.contains("security ") && !said.contains("--identity"), "the app leaves unsigned, and no certificate is asked for; victim: whoever holds the certificate the shipped apps are signed with");
    assert!(windows.contains("\non:\n  workflow_dispatch:\n  workflow_call:\n"), "the Windows workflow is started by hand or called by another");
}

#[test]
fn the_phone_is_built_by_hand_alone_and_app_without_its_desktop_feature_on_every_push() {
    let (android, test, preview) = (read(".github/workflows/android.yml"), read(".github/workflows/test.yml"), read(".github/workflows/package-preview.yml"));
    let starts = |w: &str| w.split("\non:\n").nth(1).and_then(|r| r.split("\n\n").next()).unwrap_or_default().to_string();
    assert_eq!(starts(&android), "  workflow_dispatch:", "victim: whoever reads the public tests, red on every push while the phone's screens stand behind the core");
    assert!(!android.contains("apksigner sign") && !android.contains("secrets."), "the phone package leaves unsigned: its release key is held by one person, on no runner");
    let at = |what: &str| android.find(what).unwrap_or_else(|| panic!("the phone's workflow says {what}"));
    let made = at("./gradlew --no-daemon assembleRelease");
    let sent = at("uses: actions/upload-artifact@");
    for checked in ["grep -q \"versionName='$VERSION'\"", "if \"$tools/apksigner\" verify \"$apk\" > /dev/null 2>&1; then echo \"::error::it is signed\"; exit 1; fi", "xargs -0 \"target/release/$PACK\" no-paths"] {
        assert!(made < at(checked) && at(checked) < sent, "victim: whoever signs by hand a package of another version, one already signed, or one that names the machine it was built on: {checked}");
    }
    assert!(android.contains("          path: dist/\n          if-no-files-found: error\n"), "and the package is handed over");
    assert!(!preview.contains("android") && !preview.contains("gradlew"), "no desktop package waits for the phone's");
    let bare = "run: cargo check --release --locked -p app --no-default-features --lib";
    assert!(starts(&test).starts_with("  push:\n    branches: [main, stable]\n  pull_request:") && test.contains(bare) && !android.contains(bare), "the library the phone takes is built on every push");
}
