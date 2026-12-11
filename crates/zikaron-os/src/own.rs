use std::path::{Path, PathBuf};

pub(crate) fn open_folder(dir: &Path) -> bool {
    let child = crate::spawn(std::process::Command::new("xdg-open").arg(dir).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()));
    match child {
        Ok(mut c) => {
            std::thread::spawn(move || {
                let _ = c.wait();
            });
            true
        }
        Err(_) => false,
    }
}

#[cfg(windows)]
pub const INSTALL_RECORD: &str = r"Software\Kaptonia\Zikaron";

#[cfg(windows)]
pub const RECORD_VALUE: &str = "InstallDir";

pub fn machine_default(folder: &Path, named: bool) -> PathBuf {
    let _ = named;
    folder.join(crate::machine::APP_DIR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_products_machine_directory_sits_in_the_data_folder_named_or_not() {
        let folder = Path::new("/data/folder");
        assert_eq!(machine_default(folder, false), folder.join(".zikaron-desk.d"));
        assert_eq!(machine_default(folder, true), folder.join(".zikaron-desk.d"));
    }
}
