use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_zkg");

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch(tag: &str) -> Scratch {
    let p = std::env::temp_dir().join(format!("zk-glue-holds-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("建不出草稿地");
    Scratch(p)
}

fn zkg(dir: &Path, args: &[&str]) -> (i32, String) {
    let o = Command::new(BIN).args(args).current_dir(dir).output().expect("起不动 zkg");
    (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).into_owned())
}

#[test]
fn a_kit_read_for_a_part_it_must_hold_refuses_by_name_when_the_part_is_absent_or_empty() {
    let w = scratch("has");
    std::fs::write(w.0.join("a.txt"), "有字").expect("写不下");
    std::fs::write(w.0.join("e.txt"), "").expect("写不下");
    let (code, out) = zkg(&w.0, &["pack", "--file", "a.txt=a.txt", "--file", "e.txt=e.txt", "--out", "k", "--note", ""]);
    assert_eq!(code, 0, "束该落成:{out}");

    let (code, out) = zkg(&w.0, &["verify", "--kit", "k", "--has", "files/a.txt", "--has", "files/verify.md"]);
    assert_eq!(code, 0, "束里有这两件:{out}");
    assert!(out.contains("\"ok\":true"), "{out}");

    for (want, why) in [
        ("files/b.txt", "清单里没有的一件"),
        ("files/e.txt", "在而一字没有的一件"),
        ("../a.txt", "束外的路"),
        ("entries", "目录不是一件"),
    ] {
        let (code, out) = zkg(&w.0, &["verify", "--kit", "k", "--has", "files/a.txt", "--has", want]);
        assert_eq!(code, 1, "{why} 该被拒:{out}");
        assert_eq!(out, format!("{{\"detail\":\"{want}\",\"ok\":false,\"reason\":\"E_NOT_IN_KIT\"}}"), "{why}");
    }

    let (code, out) = zkg(&w.0, &["verify", "--kit", "k"]);
    assert_eq!(code, 0, "不问哪一件时照旧只核束:{out}");
}
