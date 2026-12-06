use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const WINDOW: &str = env!("CARGO_BIN_EXE_app");

fn room(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("zk-data-window-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("a room");
    d
}

fn entries(root: &Path) -> usize {
    std::fs::read_dir(root).map(|d| d.count()).unwrap_or(0)
}

#[test]
fn the_window_given_a_data_folder_not_named_in_full_stops_before_any_window_and_says_why() {
    let (home, cwd) = (room("home"), room("cwd"));
    for rel in ["data", "./data"] {
        let out = Command::new(WINDOW)
            .current_dir(&cwd)
            .env(zikaron_os::HOME_VAR, &home)
            .env(zikaron_os::DATA_VAR, rel)
            .stdin(Stdio::null())
            .output()
            .expect("the window program runs");
        assert_eq!(out.status.code(), Some(2), "{rel}: the exit code of a stop without a window");
        assert_eq!(String::from_utf8_lossy(&out.stderr), format!("{}\n", app::window::data_line(rel)), "{rel}: the variable and what it holds, said");
        assert!(out.stdout.is_empty(), "{rel}");
        assert_eq!(entries(&cwd), 0, "{rel}: not joined to the current folder");
        assert_eq!(entries(&home), 0, "{rel}: not the system's place either");
    }
    let _ = std::fs::remove_dir_all(&home);
    let _ = std::fs::remove_dir_all(&cwd);
}
