pub const SMALL: u64 = number(include_str!("../small-version"));

const fn number(text: &str) -> u64 {
    let b = text.as_bytes();
    let (mut at, mut n) = (0, 0);
    while at < b.len() && b[at].is_ascii_digit() {
        n = n * 10 + (b[at] - b'0') as u64;
        assert!(n <= 65535, "small-version is at most 65535: a Windows program's version holds no more");
        at += 1;
    }
    assert!(at > 0 && (at == 1 || b[0] != b'0'), "small-version is one whole number, 0 for a release");
    while at < b.len() {
        assert!(b[at] == b'\n' || b[at] == b'\r', "small-version is one whole number and nothing else");
        at += 1;
    }
    n
}

pub fn joined(three: &str, small: u64) -> String {
    if small == 0 { three.to_string() } else { format!("{three}.{small}") }
}

pub fn of(three: &str) -> String {
    joined(three, SMALL)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_release_says_three_numbers_and_a_small_version_four() {
        assert_eq!(super::joined("0.2.4", 0), "0.2.4");
        assert_eq!(super::joined("0.2.4", 1), "0.2.4.1");
        assert_eq!(super::joined("0.2.4", 10), "0.2.4.10");
        assert_eq!(super::of("0.2.4"), super::joined("0.2.4", super::SMALL));
    }

    #[test]
    fn the_small_number_is_read_with_or_without_its_line_end() {
        for (text, n) in [("0", 0), ("0\n", 0), ("1\n", 1), ("12\r\n", 12), ("65535", 65535)] {
            assert_eq!(super::number(text), n, "{text:?}");
        }
        for bad in ["", "\n", "01", "1.2", " 1", "1 ", "-1", "65536", "x"] {
            assert!(std::panic::catch_unwind(|| super::number(bad)).is_err(), "{bad:?}");
        }
    }
}
