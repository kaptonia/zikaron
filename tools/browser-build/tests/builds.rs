use std::path::Path;
use std::process::Command;

#[test]
fn the_browsers_reading_layer_builds_for_a_browser_and_asks_its_host_for_randomness_alone() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = here.join("../../target/browser-build");
    let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    for (k, _) in std::env::vars().filter(|(k, _)| k.starts_with("CARGO_PROFILE_") || k.starts_with("CARGO_ENCODED") || k == "RUSTFLAGS") {
        cargo.env_remove(k);
    }
    let built = cargo.current_dir(here.join("guest")).env("CARGO_TARGET_DIR", &out).args(["build", "--release", "--locked", "--offline", "--target", "wasm32-unknown-unknown"]).output().expect("cargo starts");
    assert!(built.status.success(), "victim: a page whose reading layer took in something a browser has not:\n{}", String::from_utf8_lossy(&built.stderr));
    let module = std::fs::read(out.join("wasm32-unknown-unknown/release/browser_guest.wasm")).expect("the module");
    let asked: Vec<String> = browser_build::imports(&module).expect("a module that reads").into_iter().map(|i| format!("{}.{}", i.module, i.name)).collect();
    assert_eq!(asked, ["host.random"], "no clock, no file, no socket: only the randomness the module that ships chooses its own source for");
}

#[test]
fn a_file_that_is_no_module_reads_as_none() {
    for b in [&b""[..], b"\0asm", b"\0asm\x01\0\0\0\x02\x05\x01", b"<html>"] {
        assert!(browser_build::imports(b).is_none(), "{b:?}");
    }
    assert!(browser_build::imports(b"\0asm\x01\0\0\0").is_some_and(|i| i.is_empty()));
}
