use std::path::{Path, PathBuf};

fn sources() -> Vec<(PathBuf, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../android/app/src/main/kotlin/com/kaptonia/zikaron/app");
    let all: Vec<_> = std::fs::read_dir(dir).expect("the screens").flatten().map(|e| (e.path(), std::fs::read_to_string(e.path()).expect("read"))).collect();
    assert!(all.len() > 30, "{}", all.len());
    all
}

#[test]
fn what_is_typed_never_reaches_the_systems_saved_state_a_log_or_autofill() {
    for (at, source) in sources() {
        for never in ["rememberSaveable(", "rememberSaveable {", "rememberTextFieldState", "onSaveInstanceState", "SavedStateHandle", "util.Log", "println(", "printStackTrace"] {
            assert!(!source.contains(never), "victim: one whose passcode or recovery phrase the system writes to disk: {never} in {}", at.display());
        }
        if at.ends_with("MainActivity.kt") {
            assert!(source.contains("importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS"), "victim: one whose phone offers to keep the passcode for them");
        }
    }
}

#[test]
fn nothing_stands_between_the_camera_and_the_file_it_writes() {
    let mut takes = 0;
    for (at, source) in sources() {
        let photo = source.contains("ImageCapture");
        takes += usize::from(photo);
        for never in ["CameraEffect", "setCropAspectRatio", "saveAttributes"] {
            assert!(!source.contains(never), "victim: one whose photo is cropped or written again before it is recorded: {never} in {}", at.display());
        }
        for frames in ["ViewPort", "UseCaseGroup"] {
            assert!(!(photo && source.contains(frames)), "victim: one whose photo is cropped to what the viewfinder shows: {frames} in {}", at.display());
        }
    }
    assert_eq!(takes, 1, "photos are taken in one file");
}
