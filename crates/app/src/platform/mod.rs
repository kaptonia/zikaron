#[cfg(unix)]
mod unix;
#[cfg(all(unix, not(feature = "desktop")))]
use unix as zone;
#[cfg(feature = "desktop")]
use imp as zone;

#[cfg(feature = "desktop")]
pub mod drops;
#[cfg(feature = "desktop")]
pub mod menubar;

#[cfg(all(target_os = "macos", feature = "desktop"))]
mod macos;
#[cfg(all(target_os = "macos", feature = "desktop"))]
use macos as imp;

#[cfg(all(target_os = "linux", feature = "desktop"))]
mod linux;
#[cfg(all(target_os = "linux", feature = "desktop"))]
use linux as imp;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(all(target_os = "windows", feature = "desktop"))]
use windows as imp;
#[cfg(all(target_os = "windows", not(feature = "desktop")))]
use windows as zone;

#[cfg(all(feature = "desktop", not(any(target_os = "macos", target_os = "linux", target_os = "windows"))))]
compile_error!("no platform implementation for this system: add one file beside platform/macos.rs, platform/linux.rs and platform/windows.rs");

pub mod hosted;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pick {
    File,
    Folder,
    FileOrFolder,
}

pub type Wait = Box<dyn FnOnce() -> Result<Option<String>, crate::fault::Fault> + Send>;

pub type Asker = fn(Pick) -> Result<Wait, crate::fault::Fault>;

#[cfg(feature = "desktop")]
pub fn ask_path(kind: Pick) -> Result<Wait, crate::fault::Fault> {
    imp::ask_path(kind)
}

#[cfg(feature = "desktop")]
pub const ONE_DIALOG_TAKES_BOTH: bool = imp::ONE_DIALOG_TAKES_BOTH;

#[cfg(feature = "desktop")]
pub fn asks_file_or_folder() -> bool {
    !ONE_DIALOG_TAKES_BOTH
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Backend {
    Default,
    X11,
}

#[cfg(feature = "desktop")]
pub fn window_backend() -> Backend {
    imp::window_backend()
}

#[cfg(feature = "desktop")]
pub fn backend_of(devices: Option<drops::Devices>, display: Option<&std::ffi::OsStr>) -> Backend {
    match (devices, display) {
        (Some(drops::Devices::NewestOnly), Some(d)) if !d.is_empty() => Backend::X11,
        _ => Backend::Default,
    }
}

pub fn lock_now(file: &std::fs::File) -> bool {
    zikaron_os::lock_now(file)
}

pub fn lock_wait(file: &std::fs::File) -> bool {
    zikaron_os::lock_wait(file)
}

pub fn home_dir() -> Option<std::path::PathBuf> {
    zikaron_os::user_home()
}

pub fn app_data_dir(user_home: &std::path::Path) -> std::path::PathBuf {
    zikaron_os::app_data_dir(user_home)
}

pub fn data_dir() -> Result<std::path::PathBuf, zikaron_os::NoData> {
    zikaron_os::data_dir()
}

pub fn data_named() -> Option<std::path::PathBuf> {
    zikaron_os::data_named().ok().flatten()
}

pub fn zone_rules() -> Option<Zone> {
    zikaron_os::hosted_zone().map(Zone::from).or_else(zone::zone_rules)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Zone {
    File(Vec<u8>),
    Rule(String),
    ByYear(Vec<(i64, String)>),
}

impl From<zikaron_os::Zone> for Zone {
    fn from(z: zikaron_os::Zone) -> Zone {
        match z {
            zikaron_os::Zone::File(b) => Zone::File(b),
            zikaron_os::Zone::Rule(r) => Zone::Rule(r),
            zikaron_os::Zone::ByYear(y) => Zone::ByYear(y),
        }
    }
}

#[cfg(feature = "desktop")]
pub fn say_without_window(line: &str, sentence: &str) {
    imp::say_without_window(line, sentence)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    Line,
    Dialog(String),
}

pub fn said_without_window(unread: bool, sentence: &str) -> Said {
    if unread {
        Said::Dialog(sentence.to_string())
    } else {
        Said::Line
    }
}

#[cfg(unix)]
pub fn unread(fd: std::os::fd::BorrowedFd<'_>) -> bool {
    unix::unread(fd)
}

#[cfg(feature = "desktop")]
pub fn open_package(path: &std::path::Path, form: Option<crate::update::Form>) -> bool {
    imp::open_package(path, form)
}

#[cfg(not(feature = "desktop"))]
pub fn open_package(path: &std::path::Path, form: Option<crate::update::Form>) -> bool {
    form == Some(crate::update::Form::Apk) && hosted::install(path)
}

#[cfg(feature = "desktop")]
pub fn user_temp_dir() -> Option<std::path::PathBuf> {
    imp::user_temp_dir()
}

#[cfg(feature = "desktop")]
pub fn menu_bar(words: &menubar::Words) {
    imp::menu_bar(words)
}

#[cfg(feature = "desktop")]
pub fn menu_takes_key(chars: &str) -> bool {
    imp::menu_takes_key(chars)
}

#[cfg(feature = "desktop")]
pub fn menu_bar_read() -> Vec<(String, Vec<(String, String, bool)>)> {
    imp::menu_bar_read()
}
