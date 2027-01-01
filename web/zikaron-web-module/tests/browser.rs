use std::path::Path;
use std::process::Command;

#[test]
fn the_module_builds_for_a_browser_and_is_called_by_its_own_names_alone() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = here.join("target/browser-build");
    let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("CARGO_PROFILE_") || k.starts_with("CARGO_ENCODED") || k == "RUSTFLAGS") {
        cargo.env_remove(k);
    }
    let built = cargo.current_dir(&here).env("CARGO_TARGET_DIR", &out).args(["build", "--release", "--locked", "--offline", "--target", "wasm32-unknown-unknown", "-p", "zikaron-web-module"]).output().expect("cargo starts");
    assert!(built.status.success(), "victim: a page whose core took in something a browser has not:\n{}", String::from_utf8_lossy(&built.stderr));
    let module = std::fs::read(out.join("wasm32-unknown-unknown/release/zikaron_web_module.wasm")).expect("the module");
    let asked: Vec<String> = browser_build::imports(&module).expect("a module that reads").into_iter().map(|i| format!("{}.{}", i.module, i.name)).collect();
    assert_eq!(asked, ["host.random"], "no clock, no file, no socket: only randomness, from the page");
    let mut calls = browser_build::exported_calls(&module).expect("a module that reads");
    calls.retain(|c| c != "__getrandom_custom");
    calls.sort();
    assert_eq!(calls, ["answer", "boot", "file", "free", "given", "kept", "longest", "out", "page", "room", "saved", "step", "tick"]);
}
