use std::io::Read;

pub const COMMIT: &str = "8f39b89";

pub const SHA256: &str = "156f4bdbde9c52d01814600013e0a273f0118dc2de98975f3c8c63427ec79074";

pub const LEN: u64 = 944_632;

pub const CARRIED_BY: &str = "0.2.4";

pub const PINNED: [(&str, &str); 1] = [("x86_64", SHA256)];

fn pinned(arch: &str) -> Result<&'static str, String> {
    PINNED.iter().find(|(a, _)| *a == arch).map(|(_, want)| *want).ok_or_else(|| format!("no AppImage runtime is pinned for {arch} (pinned: {})", PINNED.iter().map(|(a, _)| *a).collect::<Vec<_>>().join(", ")))
}

pub fn url_for(arch: &str) -> Result<String, String> {
    pinned(arch).map(|_| format!("https://github.com/kaptonia/zikaron/releases/download/v{CARRIED_BY}/ZIKARON-{CARRIED_BY}-{arch}.AppImage"))
}

pub fn cut(arch: &str, appimage: impl Read) -> Result<Vec<u8>, String> {
    let want = pinned(arch)?;
    let mut head = Vec::new();
    appimage.take(LEN).read_to_end(&mut head).map_err(|e| e.to_string())?;
    check_against(&head, want).map(|_| head)
}

pub fn check(bytes: &[u8]) -> Result<String, String> {
    check_against(bytes, SHA256)
}

pub fn check_for(arch: &str, bytes: &[u8]) -> Result<String, String> {
    check_against(bytes, pinned(arch)?)
}

pub fn check_against(bytes: &[u8], want: &str) -> Result<String, String> {
    let got = crate::sha256::hex(bytes);
    if got == want {
        Ok(got)
    } else {
        Err(format!("the AppImage runtime is not the pinned one (type2-runtime {COMMIT}): sha256 {got} of {} bytes, wanted {want}", bytes.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_pinned_bytes_pass() {
        assert_eq!(SHA256.len(), 64);
        assert!(SHA256.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
        let bytes = b"a runtime".to_vec();
        let want = crate::sha256::hex(&bytes);
        assert_eq!(check_against(&bytes, &want), Ok(want.clone()));
        let mut other = bytes.clone();
        other[0] ^= 1;
        for (form, b) in [("one byte changed", other), ("one byte cut", bytes[..bytes.len() - 1].to_vec()), ("nothing", Vec::new())] {
            let e = check_against(&b, &want).err().unwrap_or_else(|| panic!("{form}: refused"));
            assert!(e.contains(&want) && e.contains(&crate::sha256::hex(&b)) && e.contains(COMMIT), "{form}: {e}");
        }
    }

    #[test]
    fn an_architecture_without_a_pin_is_refused_by_name() {
        let e = check_for("x86_64", b"other bytes").err().expect("not the pinned bytes");
        assert!(e.contains(SHA256), "{e}");
        let e = check_for("aarch64", b"anything").err().expect("no pin");
        assert!(e.contains("no AppImage runtime is pinned for aarch64") && e.contains("x86_64"), "{e}");
        assert_eq!(url_for("aarch64").err(), Some(e), "nor is there an address to fetch one from");
        assert_eq!(cut("aarch64", &b"anything"[..]).err(), url_for("aarch64").err());
        assert_eq!(url_for("x86_64").as_deref(), Ok("https://github.com/kaptonia/zikaron/releases/download/v0.2.4/ZIKARON-0.2.4-x86_64.AppImage"), "a full release's own file, which stays as it is; victim: one whose packaging stops the day a moving build changes");
    }

    #[test]
    fn what_is_cut_from_an_appimage_is_its_first_bytes_and_only_the_pinned_ones() {
        let long = vec![7u8; LEN as usize + 10];
        let e = cut("x86_64", &long[..]).err().expect("not the pinned bytes");
        assert!(e.contains(&crate::sha256::hex(&long[..LEN as usize])) && e.contains("of 944632 bytes"), "read to the pinned length and no further: {e}");
        let e = cut("x86_64", &long[..99]).err().expect("a download cut short; victim: one who would package half a runtime");
        assert!(e.contains("of 99 bytes") && e.contains(SHA256), "{e}");
    }
}
