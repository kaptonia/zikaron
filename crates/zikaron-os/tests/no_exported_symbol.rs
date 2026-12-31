use std::path::{Path, PathBuf};

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("a folder of sources").flatten() {
        let p = e.path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn exports(text: &str) -> Vec<usize> {
    let word = |line: &str| line.split("//").next().unwrap_or("").split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| matches!(w, "no_mangle" | "export_name"));
    text.lines().enumerate().filter(|(_, l)| word(l)).map(|(i, _)| i + 1).collect()
}

#[test]
fn nothing_here_is_given_the_whole_program_as_a_global_symbol() {
    assert_eq!(exports("#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn renameat2() {}\n#[unsafe(export_name = \"renameat2\")]\n// no_mangle\npub fn plain() {}\n"), [1, 3], "each way of exporting is seen, and a comment is not one");
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    assert!(files.iter().any(|f| f.ends_with("musl.rs")) && files.len() > 3, "the crate's sources are read: {files:?}");
    let found: Vec<String> = files.iter().flat_map(|f| exports(&std::fs::read_to_string(f).expect("source")).into_iter().map(move |n| format!("{}:{n}", f.display()))).collect();
    assert!(found.is_empty(), "victim: one whose program takes this crate from two products of the family, and does not link for a symbol defined twice: {found:?}");
}
