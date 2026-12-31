use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Zone {
    File(Vec<u8>),
    Rule(String),
    ByYear(Vec<(i64, String)>),
}

static HOSTED_HOME: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
static HOSTED_ZONE: std::sync::OnceLock<Zone> = std::sync::OnceLock::new();
static HOSTED_PROXIES: std::sync::RwLock<Option<crate::Proxies>> = std::sync::RwLock::new(None);

fn set_once<T: PartialEq + std::fmt::Debug>(slot: &std::sync::OnceLock<T>, value: T, what: &str) -> Result<(), String> {
    match slot.set(value) {
        Ok(()) => Ok(()),
        Err(value) if slot.get() == Some(&value) => Ok(()),
        Err(value) => Err(format!("{what} is already {:?}; not set to {value:?}", slot.get())),
    }
}

fn home_given(dir: &Path) -> Result<std::path::PathBuf, String> {
    if dir.as_os_str().is_empty() || !dir.is_absolute() {
        return Err(format!("the user's home must be an absolute path, not {:?}", dir.display().to_string()));
    }
    Ok(dir.to_path_buf())
}

pub fn set_user_home(dir: &Path) -> Result<(), String> {
    set_once(&HOSTED_HOME, home_given(dir)?, "the user's home")
}

pub(crate) fn hosted_home() -> Option<std::path::PathBuf> {
    HOSTED_HOME.get().cloned()
}

pub fn set_zone_rules(zone: Zone) -> Result<(), String> {
    set_once(&HOSTED_ZONE, zone, "the zone rules")
}

pub fn hosted_zone() -> Option<Zone> {
    HOSTED_ZONE.get().cloned()
}

pub fn set_system_proxies(proxies: crate::Proxies) {
    *HOSTED_PROXIES.write().unwrap_or_else(|e| e.into_inner()) = Some(proxies);
}

const HOST_READS_PROXIES: bool = cfg!(any(target_os = "android", target_os = "ios"));

fn proxies_or(given: Option<crate::Proxies>, hosted: bool, read: fn() -> Option<crate::Proxies>) -> Option<crate::Proxies> {
    match given {
        Some(p) => Some(p),
        None if hosted => None,
        None => read(),
    }
}

pub(crate) fn system_or(read: fn() -> Option<crate::Proxies>) -> Option<crate::Proxies> {
    let given = HOSTED_PROXIES.read().unwrap_or_else(|e| e.into_inner()).clone();
    proxies_or(given, HOST_READS_PROXIES, read)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_hosted_value_is_set_once_and_a_different_one_after_it_is_refused() {
        let slot = std::sync::OnceLock::new();
        assert_eq!(super::set_once(&slot, 1u8, "n"), Ok(()));
        assert_eq!(super::set_once(&slot, 1u8, "n"), Ok(()), "the same again is no change");
        let e = super::set_once(&slot, 2u8, "n").expect_err("a different one");
        assert!(e.starts_with("n is already Some(1)"), "{e}");
        assert_eq!(slot.get(), Some(&1), "the first stands");
    }

    #[test]
    fn a_hosted_home_is_an_absolute_path_only() {
        use std::path::Path;
        for bad in ["", "relative/home", "./home"] {
            assert!(super::home_given(Path::new(bad)).is_err(), "{bad:?}");
        }
        let here = std::env::temp_dir();
        assert_eq!(super::home_given(&here), Ok(here.clone()));
        assert!(super::set_user_home(Path::new("relative")).is_err());
        assert_eq!(super::hosted_home(), None, "a refused home is not kept");
    }

    #[test]
    fn the_hosts_proxies_come_first_and_without_them_a_phone_reads_none_and_a_desktop_its_own() {
        use crate::proxy::Place;
        use crate::Proxies;
        fn at(host: &str, port: u16) -> Option<Place> {
            Some(Place { scheme: "http".into(), host: host.into(), port, user: None, pass: None })
        }
        fn desktop() -> Option<Proxies> {
            Some(Proxies { http: at("127.0.0.1", 1), ..Proxies::default() })
        }
        let given = Proxies { https: at("10.0.0.1", 8080), exceptions: vec!["*.local".into()], ..Proxies::default() };
        assert_eq!(super::proxies_or(Some(given.clone()), true, desktop), Some(given.clone()), "a phone: the host's");
        assert_eq!(super::proxies_or(Some(given.clone()), false, desktop), Some(given), "a desktop given them: the host's");
        assert_eq!(super::proxies_or(None, true, desktop), None, "a phone with none given: none read");
        assert_eq!(super::proxies_or(None, false, desktop), desktop(), "a desktop: its own");
        let here = if super::HOST_READS_PROXIES { None } else { desktop() };
        assert_eq!(super::system_or(desktop), here, "nothing is given here: a phone reads none, a desktop its own");
    }
}
