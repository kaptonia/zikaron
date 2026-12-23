#[test]
fn the_sender_depends_on_no_third_party_crate() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).expect("the manifest");
    let deps = manifest.split("[dependencies]").nth(1).expect("dependencies");
    let third: Vec<&str> = deps.lines().map(str::trim).take_while(|l| !l.starts_with('[')).filter(|l| !l.is_empty() && !l.starts_with('#') && !l.contains("path =")).collect();
    assert!(third.is_empty(), "{third:?}");
}
