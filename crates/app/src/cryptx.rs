pub use zikaron_vault::words::{begins_a_word, derive, entropy_of, phrase_of, PhraseTrouble};

pub use zikaron_seal::crypto::{aes128_ctr, derivations, hkdf_sha256, hmac_sha256, scrypt, xchacha_open, xchacha_seal};

pub fn pbkdf2_sha256(password: &[u8], salt: &[u8], c: u32, out: &mut [u8]) -> bool {
    if c == 0 {
        return false;
    }
    zikaron_seal::crypto::derived_once();
    pbkdf2::pbkdf2_hmac::<sha2::Sha256>(password, salt, c, out);
    true
}

pub struct Sha256Stream(sha2::Sha256);

impl Sha256Stream {
    pub fn new() -> Sha256Stream {
        use sha2::Digest as _;
        Sha256Stream(sha2::Sha256::new())
    }

    pub fn update(&mut self, bytes: &[u8]) {
        use sha2::Digest as _;
        self.0.update(bytes);
    }

    pub fn finish(self) -> [u8; 32] {
        use sha2::Digest as _;
        self.0.finalize().into()
    }
}

impl Default for Sha256Stream {
    fn default() -> Sha256Stream {
        Sha256Stream::new()
    }
}

pub fn strangers(words: &[crate::secret::Secret; crate::family::WORDS]) -> [bool; crate::family::WORDS] {
    let mut out = [false; crate::family::WORDS];
    for (i, w) in words.iter().enumerate() {
        let w = w.expose().trim();
        out[i] = !w.is_empty() && !zikaron_vault::words::listed(w);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }

    #[test]
    fn scrypt_rfc_vector() {
        let mut dk = [0u8; 64];
        assert!(scrypt(b"password", b"NaCl", 1024, 8, 16, &mut dk));
        assert_eq!(hex(&dk[..8]), "fdbabe1c9d347200");
        assert!(!scrypt(b"x", b"y", 1000, 8, 1, &mut dk[..32]));
    }

    #[test]
    fn hkdf_and_xchacha_vectors() {
        let mut okm = [0u8; 42];
        assert!(hkdf_sha256(&[0x0b; 22], b"", &mut okm));
        assert_eq!(hex(&okm[..16]), "8da4e775a563c18f715f802a063c5a31");
        let key: [u8; 32] = core::array::from_fn(|i| 0x80 + i as u8);
        let nonce: [u8; 24] = core::array::from_fn(|i| 0x40 + i as u8);
        let aad = [0x50, 0x51, 0x52, 0x53, 0xc0, 0xc1, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7];
        let msg = b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
        let ct = xchacha_seal(&key, &nonce, &aad, msg).unwrap();
        assert_eq!(hex(&ct[ct.len() - 16..]), "c0875924c1c7987947deafd8780acf49");
        assert_eq!(xchacha_open(&key, &nonce, &aad, &ct).unwrap(), msg.to_vec());
        let mut bad = aad;
        bad[0] ^= 1;
        assert!(xchacha_open(&key, &nonce, &bad, &ct).is_none());
    }
}
