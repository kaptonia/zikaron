use crate::lang::{fill1, Key};

type Opener = std::sync::Arc<dyn Fn(&str) -> Result<(), String> + Send + Sync>;

static OPENER: std::sync::RwLock<Option<Opener>> = std::sync::RwLock::new(None);
static OUTBOX: std::sync::OnceLock<String> = std::sync::OnceLock::new();

pub fn set_opener(f: impl Fn(&str) -> Result<(), String> + Send + Sync + 'static) {
    *OPENER.write().unwrap_or_else(|e| e.into_inner()) = Some(std::sync::Arc::new(f));
}

static INSTALLER: std::sync::RwLock<Option<Opener>> = std::sync::RwLock::new(None);
static INSTALLER_SAID: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

pub fn set_installer(f: impl Fn(&str) -> Result<(), String> + Send + Sync + 'static) {
    *INSTALLER.write().unwrap_or_else(|e| e.into_inner()) = Some(std::sync::Arc::new(f));
}

pub fn install(path: &std::path::Path) -> bool {
    let installer = INSTALLER.read().unwrap_or_else(|e| e.into_inner()).clone();
    let got = installer.map_or_else(|| Err(String::new()), |f| f(&path.display().to_string()));
    let went = got.is_ok();
    *INSTALLER_SAID.lock().unwrap_or_else(|e| e.into_inner()) = got.err();
    went
}

pub fn installer_said() -> Option<String> {
    INSTALLER_SAID.lock().unwrap_or_else(|e| e.into_inner()).take()
}

pub fn set_outbox(dir: &str) -> Result<(), String> {
    if dir.is_empty() || !std::path::Path::new(dir).is_absolute() {
        return Err(format!("the outbox must be an absolute path, not {dir:?}"));
    }
    match OUTBOX.set(dir.to_string()) {
        Ok(()) => Ok(()),
        Err(again) if OUTBOX.get() == Some(&again) => Ok(()),
        Err(again) => Err(format!("the outbox is already {:?}; not set to {again:?}", OUTBOX.get().map(String::as_str).unwrap_or_default())),
    }
}

pub fn kept_dir() -> String {
    let Some(o) = OUTBOX.get() else { return String::new() };
    let kept = std::path::Path::new(o).parent().map(|p| p.join("kept")).unwrap_or_else(|| std::path::PathBuf::from(o));
    let _ = std::fs::create_dir_all(&kept);
    kept.display().to_string()
}

pub fn open_url(url: &str) -> Result<(), String> {
    let opener = OPENER.read().unwrap_or_else(|e| e.into_inner()).clone();
    match opener {
        Some(f) => f(url),
        None => Err(fill1(Key::NoLinkOpener, url)),
    }
}

pub const E_URL_SCHEME: &str = "E_APP_URL_SCHEME";

pub fn foreign_ok(url: &str) -> Result<String, &'static str> {
    let lower = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    let (full, rest) = if lower.starts_with("https://") {
        (url.to_string(), &url[8..])
    } else if lower.starts_with("http://") {
        (url.to_string(), &url[7..])
    } else if bare_host(url) {
        (format!("https://{url}"), url)
    } else {
        return Err(E_URL_SCHEME);
    };
    if rest.is_empty() || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(E_URL_SCHEME);
    }
    Ok(full)
}

fn bare_host(url: &str) -> bool {
    let head = url.split(['/', '?', '#']).next().unwrap_or_default();
    let host = match head.split_once(':') {
        Some((h, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => h,
        Some(_) => return false,
        None => head,
    };
    host.contains('.') && !host.starts_with('.') && !host.ends_with('.') && !host.contains("..") && !host.chars().any(|c| c.is_whitespace() || c.is_control() || c == '@')
}

pub fn open_foreign(url: &str) -> Result<(), String> {
    let full = foreign_ok(url).map_err(str::to_string)?;
    open_url(&full)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_outbox_is_the_hosts_folder_set_once_and_none_set_is_no_folder() {
        assert_eq!(super::kept_dir(), "", "none set: no folder, which the seam refuses by name");
        assert!(super::set_outbox("").is_err());
        assert!(super::set_outbox("relative/out").is_err());
        assert_eq!(super::kept_dir(), "", "a refused folder is not kept");
        let out = std::env::temp_dir().join("zikaron-outbox").to_string_lossy().into_owned();
        assert_eq!(super::set_outbox(&out), Ok(()));
        assert_eq!(super::set_outbox(&out), Ok(()), "the same again is no change");
        let other = std::env::temp_dir().join("zikaron-outbox-other").to_string_lossy().into_owned();
        let e = super::set_outbox(&other).expect_err("a different one");
        assert!(e.contains("already") && e.contains(&format!("{other:?}")), "{e}");
        let kept = std::path::Path::new(&out).parent().map(|p| p.join("kept")).expect("a parent").display().to_string();
        assert_eq!(super::kept_dir(), kept, "the first stands, and fetched files are kept beside it where a start does not clear them");
    }

    #[test]
    fn links_open_through_the_hosts_opener_the_last_one_set() {
        assert!(super::open_url("https://a.example").expect_err("no opener").contains("https://a.example"));
        super::set_opener(|_| Err("first".to_string()));
        let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let kept = seen.clone();
        super::set_opener(move |u| {
            kept.lock().expect("seen").push(u.to_string());
            Ok(())
        });
        assert_eq!(super::open_url("https://a.example/x"), Ok(()));
        assert_eq!(*seen.lock().expect("seen"), vec!["https://a.example/x".to_string()]);
    }

    #[test]
    fn only_a_web_address_is_handed_to_the_host_and_a_bare_host_goes_as_https() {
        assert_eq!(super::foreign_ok("https://a.example/tx/0x1"), Ok("https://a.example/tx/0x1".to_string()));
        assert_eq!(super::foreign_ok("HTTP://a.example"), Ok("HTTP://a.example".to_string()));
        assert_eq!(super::foreign_ok("a.example:8545/x"), Ok("https://a.example:8545/x".to_string()));
        for bad in ["", "https://", "intent://a.example#Intent;end", "file:///sdcard/x", "javascript:alert(1)", "tel:112", "https://a.example/a b", "user@a.example", "a"] {
            assert_eq!(super::foreign_ok(bad), Err(super::E_URL_SCHEME), "victim: a tap on an address that starts another app: {bad:?}");
        }
    }
}
