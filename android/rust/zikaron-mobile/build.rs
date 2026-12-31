use std::path::PathBuf;

fn main() {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let workspace = here.join("..");
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    println!("cargo:rerun-if-changed={}", workspace.join("Cargo.lock").display());
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=ZIKARON_GRADLE_NOTICES");
    let quickjs = workspace.join("rquickjs-sys");
    let licence = out.join("QuickJS-LICENSE.txt");
    std::fs::copy(quickjs.join("quickjs/LICENSE"), &licence).unwrap_or_else(|e| panic!("third-party notices: QuickJS licence: {e}"));
    let manifest = std::fs::read_to_string(quickjs.join("Cargo.toml")).unwrap_or_else(|e| panic!("third-party notices: rquickjs-sys manifest: {e}"));
    let field = |k: &str| manifest.lines().find_map(|l| l.trim().strip_prefix(k).and_then(|r| r.trim().strip_prefix('=')).map(|v| v.trim().trim_matches('"').to_string())).unwrap_or_default();
    let patched = out.join("rquickjs-sys.txt");
    std::fs::write(&patched, format!("rquickjs-sys {} \u{b7} {} \u{b7} built from the patched copy in android/rust/rquickjs-sys\n", field("version"), field("license"))).unwrap_or_else(|e| panic!("third-party notices: {e}"));
    let fonts = workspace.join("../../crates/zikaron-ui/fonts");
    let mut extra = vec![patched, licence, fonts.join("OFL-Inter.txt"), fonts.join("OFL-JetBrainsMono.txt"), fonts.join("OFL-NotoSansSC.txt")];
    if let Some(g) = std::env::var_os("ZIKARON_GRADLE_NOTICES").map(PathBuf::from).filter(|p| p.is_file()) {
        println!("cargo:rerun-if-changed={}", g.display());
        extra.push(g);
    }
    println!("cargo:rustc-env=ZIKARON_OWN_LICENCE_NAMES={}", zikaron_pack::own::LICENCES.join(","));
    let target = std::env::var("TARGET").expect("TARGET");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let notices = zikaron_pack::notices::make(&cargo, &workspace.join("Cargo.toml"), &target, &["zikaron-mobile"], &extra).unwrap_or_else(|e| panic!("third-party notices: {e}"));
    std::fs::write(out.join("third-party-notices.txt"), notices).unwrap_or_else(|e| panic!("third-party notices: {e}"));
}
