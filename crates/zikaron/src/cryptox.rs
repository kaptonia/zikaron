use k256::ecdsa::{RecoveryId, Signature, SigningKey, VerifyingKey};
use sha2::{Digest as _, Sha256};
use sha3::Keccak256;

pub const N: [u8; 32] = [
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfe,
    0xba, 0xae, 0xdc, 0xe6, 0xaf, 0x48, 0xa0, 0x3b, 0xbf, 0xd2, 0x5e, 0x8c, 0xd0, 0x36, 0x41, 0x41,
];

pub const HALF_N: [u8; 32] = [
    0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0x5d, 0x57, 0x6e, 0x73, 0x57, 0xa4, 0x50, 0x1d, 0xdf, 0xe9, 0x2f, 0x46, 0x68, 0x1b, 0x20, 0xa0,
];

pub fn sha256(b: &[u8]) -> [u8; 32] {
    let out = Sha256::digest(b);
    let mut r = [0u8; 32];
    r.copy_from_slice(&out);
    r
}

pub fn keccak256(b: &[u8]) -> [u8; 32] {
    let out = Keccak256::digest(b);
    let mut r = [0u8; 32];
    r.copy_from_slice(&out);
    r
}

pub fn in_range(x: &[u8; 32]) -> bool {
    x.iter().any(|&b| b != 0) && x[..] < N[..]
}

pub fn is_low_s(s: &[u8; 32]) -> bool {
    s[..] <= HALF_N[..]
}

fn address_of_key(vk: &VerifyingKey) -> [u8; 20] {
    let pt = vk.to_encoded_point(false);
    let mut key = [0u8; 65];
    key.copy_from_slice(pt.as_bytes());
    address_of_pubkey(&key)
}

pub fn address_of_pubkey(key: &[u8; 65]) -> [u8; 20] {
    let h = keccak256(&key[1..]);
    let mut a = [0u8; 20];
    a.copy_from_slice(&h[12..]);
    a
}

pub fn recover_pubkey(digest: &[u8; 32], r: &[u8; 32], s: &[u8; 32], recid: u8) -> Option<[u8; 65]> {
    let sig = Signature::from_scalars(*r, *s).ok()?;
    let rid = RecoveryId::from_byte(recid)?;
    let vk = VerifyingKey::recover_from_prehash(digest, &sig, rid).ok()?;
    vk.to_encoded_point(false).as_bytes().try_into().ok()
}

pub fn recover_address(digest: &[u8; 32], r: &[u8; 32], s: &[u8; 32], recid: u8) -> Option<[u8; 20]> {
    let mut asked = [0u8; 97];
    asked[..32].copy_from_slice(digest);
    asked[32..64].copy_from_slice(r);
    asked[64..96].copy_from_slice(s);
    asked[96] = recid;
    if let Some(a) = RECOVERED.lock().unwrap_or_else(|e| e.into_inner()).get(&asked) {
        return Some(a);
    }
    let a = recover_pubkey(digest, r, s, recid).map(|k| address_of_pubkey(&k))?;
    RECOVERED.lock().unwrap_or_else(|e| e.into_inner()).put(asked, a);
    Some(a)
}

type Asked = [u8; 97];

struct Recovered {
    now: std::collections::BTreeMap<Asked, [u8; 20]>,
    before: std::collections::BTreeMap<Asked, [u8; 20]>,
}

static RECOVERED: std::sync::Mutex<Recovered> = std::sync::Mutex::new(Recovered { now: std::collections::BTreeMap::new(), before: std::collections::BTreeMap::new() });

const RECOVERED_HELD: usize = 32_768;

impl Recovered {
    fn get(&mut self, asked: &Asked) -> Option<[u8; 20]> {
        if let Some(a) = self.now.get(asked) {
            return Some(*a);
        }
        let a = self.before.get(asked).copied()?;
        self.put(*asked, a);
        Some(a)
    }

    fn put(&mut self, asked: Asked, a: [u8; 20]) {
        if self.now.len() >= RECOVERED_HELD {
            self.before = std::mem::take(&mut self.now);
        }
        self.now.insert(asked, a);
    }
}

pub fn sign_digest(privkey: &[u8; 32], digest: &[u8; 32]) -> Option<([u8; 32], [u8; 32], u8)> {
    let sk = SigningKey::from_slice(privkey).ok()?;
    let (sig, rid): (Signature, RecoveryId) = sk.sign_prehash_recoverable(digest).ok()?;
    let mut r = [0u8; 32];
    let mut s = [0u8; 32];
    r.copy_from_slice(&sig.r().to_bytes());
    s.copy_from_slice(&sig.s().to_bytes());
    Some((r, s, 27 + rid.to_byte()))
}

pub fn address_of_privkey(privkey: &[u8; 32]) -> Option<[u8; 20]> {
    let sk = SigningKey::from_slice(privkey).ok()?;
    Some(address_of_key(sk.verifying_key()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_recovered_key_is_the_signers_and_its_address_the_recovered_address() {
        let key = [0x2a; 32];
        let digest = keccak256(b"a transaction's signing payload");
        let (r, s, v) = sign_digest(&key, &digest).expect("signed");
        let recid = v - 27;
        let pubkey = recover_pubkey(&digest, &r, &s, recid).expect("recovered");
        assert_eq!(pubkey[0], 4);
        assert_eq!(Some(address_of_pubkey(&pubkey)), address_of_privkey(&key));
        assert_eq!(recover_address(&digest, &r, &s, recid), address_of_privkey(&key));
        assert_eq!(recover_address(&digest, &r, &s, recid), address_of_privkey(&key), "asked again, the same answer");
        assert_ne!(recover_address(&keccak256(b"another payload"), &r, &s, recid), address_of_privkey(&key), "another digest is another question");
        assert_ne!(recover_address(&digest, &r, &s, recid ^ 1), address_of_privkey(&key), "another parity is another question");
        let other = recover_pubkey(&keccak256(b"another payload"), &r, &s, recid);
        assert_ne!(other.map(|k| address_of_pubkey(&k)), address_of_privkey(&key));
    }

    #[test]
    fn what_is_held_of_the_recoveries_is_bounded_and_the_last_used_stays() {
        let mut held = Recovered { now: Default::default(), before: Default::default() };
        let asked = |n: usize| -> Asked {
            let mut a = [0u8; 97];
            a[..8].copy_from_slice(&(n as u64).to_be_bytes());
            a
        };
        held.put(asked(0), [7; 20]);
        for n in 1..=3 * RECOVERED_HELD {
            held.put(asked(n), [1; 20]);
            assert_eq!(held.get(&asked(0)), Some([7; 20]), "asked all along, it stays");
            assert!(held.now.len() + held.before.len() <= 2 * RECOVERED_HELD);
        }
        assert_eq!(held.get(&asked(1)), None, "not asked since, it went");
    }
}
