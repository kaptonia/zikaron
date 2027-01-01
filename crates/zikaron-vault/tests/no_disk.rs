use std::path::Path;

#[test]
fn what_a_page_builds_too_opens_no_file_socket_thread_or_clock_of_its_own() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for name in ["zikaron-layout", "zikaron-ledger", "zikaron-vault", "zikaron-webunlock"] {
        let mut read = 0;
        for e in std::fs::read_dir(crates.join(name).join("src")).expect("the source").flatten() {
            let text = std::fs::read_to_string(e.path()).expect("a source file");
            read += 1;
            for w in ["std::fs", "std::net", "std::thread", "std::process", "std::env", "Instant", "SystemTime", "zikaron_os", "getrandom", "unsafe {"] {
                assert!(!text.contains(w), "victim: one whose page stops at a call only a desktop answers: {name}/{} says {w}", e.file_name().to_string_lossy());
            }
        }
        assert!(read > 0, "{name}");
    }
}
