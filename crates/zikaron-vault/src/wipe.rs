use zeroize::Zeroize;

pub fn wipe(b: &mut [u8]) {
    b.zeroize();
}

pub fn wipe_string(s: &mut String) {
    s.zeroize();
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_is_wiped_reads_as_zeros_and_a_text_as_empty() {
        let mut b = [7u8; 33];
        super::wipe(&mut b);
        assert_eq!(b, [0u8; 33]);
        let mut s = String::from("twelve words");
        super::wipe_string(&mut s);
        assert!(s.is_empty());
    }
}
