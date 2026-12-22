use app::lang::{both, fill1, fill2, t, Key};
use app::platform::{said_without_window, Said};

fn sentences() -> Vec<(&'static str, String)> {
    vec![
        ("data", fill2(Key::SaidNoWindowData, zikaron_os::DATA_VAR, "rel/x")),
        ("args", t(Key::SaidNoWindowArgs).to_string()),
        ("failed", fill1(Key::SaidNoWindowFailed, "no Metal device")),
    ]
}

#[test]
fn with_no_one_reading_stderr_each_no_window_sentence_is_a_dialog_and_otherwise_only_the_line() {
    for (form, sentence) in sentences() {
        assert_eq!(said_without_window(true, &sentence), Said::Dialog(sentence.clone()), "{form}: no one reads: the dialog says the sentence");
        assert_eq!(said_without_window(false, &sentence), Said::Line, "{form}: someone reads: the line alone");
    }
}

#[cfg(unix)]
#[test]
fn stderr_is_unread_when_it_is_the_null_device_and_read_when_a_pipe_or_a_file() {
    use std::os::fd::AsFd;
    let null = std::fs::OpenOptions::new().write(true).open("/dev/null").expect("the null device");
    assert!(app::platform::unread(null.as_fd()), "the null device: no one reads");
    let (_reader, writer) = std::io::pipe().expect("a pipe");
    assert!(!app::platform::unread(writer.as_fd()), "a pipe: someone reads");
    let at = std::env::temp_dir().join(format!("zk-no-window-said-{}", std::process::id()));
    let file = std::fs::File::create(&at).expect("a file");
    assert!(!app::platform::unread(file.as_fd()), "a file: it is kept to be read");
    let _ = std::fs::remove_file(&at);
}

#[test]
fn the_data_folder_sentence_says_what_happened_then_what_to_do() {
    let (zh, en) = both(Key::SaidNoWindowData);
    let (zh_first, zh_next) = zh.split_once('。').expect("two sentences");
    assert!(zh_first.contains("{0}") && zh_first.contains("{1}"), "{zh}");
    assert!(zh_next.starts_with('请') && zh_next.ends_with('。'), "the second part starts with 请: {zh}");
    let (en_first, en_next) = en.split_once(". ").expect("two sentences");
    assert!(en_first.contains("{0}") && en_first.contains("{1}") && !en_next.is_empty() && en_next.ends_with('.'), "{en}");
}
