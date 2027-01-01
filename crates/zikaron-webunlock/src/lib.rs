#![forbid(unsafe_code)]

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use zeroize::Zeroize;

pub const FORM: &str = "web-unlock/";
pub const VERSION: u64 = 1;
pub const SECRET: usize = 32;
pub const INPUT: usize = 32;
pub const SALT: usize = 32;
pub const NONCE: usize = 24;
pub const CREDENTIAL_MAX: usize = 1023;

const TAG: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    pub credential: Vec<u8>,
    pub input: [u8; INPUT],
}

#[derive(Clone, Copy)]
pub struct Fresh {
    pub salt: [u8; SALT],
    pub nonce: [u8; NONCE],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    Shape,
    Newer(u64),
    Secret,
}

pub struct Opened(Vec<u8>);

impl Opened {
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for Opened {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

fn key_of(product: &str, secret: &[u8; SECRET], salt: &[u8; SALT]) -> Option<[u8; 32]> {
    let mut key = [0u8; 32];
    hkdf::Hkdf::<sha2::Sha256>::new(Some(salt), secret).expand_multi_info(&[FORM.as_bytes(), product.as_bytes()], &mut key).ok()?;
    Some(key)
}

fn front(head: &Head, fresh: &Fresh) -> Vec<u8> {
    let mut out = format!("{FORM}{VERSION}\n").into_bytes();
    out.extend_from_slice(&(head.credential.len() as u16).to_be_bytes());
    out.extend_from_slice(&head.credential);
    out.extend_from_slice(&head.input);
    out.extend_from_slice(&fresh.salt);
    out.extend_from_slice(&fresh.nonce);
    out
}

struct Read<'a> {
    head: Head,
    fresh: Fresh,
    front: &'a [u8],
    sealed: &'a [u8],
}

fn read(bytes: &[u8]) -> Result<Read<'_>, Refused> {
    let rest = bytes.strip_prefix(FORM.as_bytes()).ok_or(Refused::Shape)?;
    let end = rest.iter().take(21).position(|b| *b == b'\n').ok_or(Refused::Shape)?;
    let version = std::str::from_utf8(&rest[..end]).ok().filter(|v| v.bytes().all(|b| b.is_ascii_digit())).and_then(|v| v.parse::<u64>().ok()).ok_or(Refused::Shape)?;
    if version > VERSION {
        return Err(Refused::Newer(version));
    }
    if version != VERSION {
        return Err(Refused::Shape);
    }
    let mut at = FORM.len() + end + 1;
    let mut take = |n: usize| -> Result<&[u8], Refused> {
        let part = bytes.get(at..at + n).ok_or(Refused::Shape)?;
        at += n;
        Ok(part)
    };
    let n = take(2)?;
    let n = u16::from_be_bytes([n[0], n[1]]) as usize;
    if n == 0 || n > CREDENTIAL_MAX {
        return Err(Refused::Shape);
    }
    let credential = take(n)?.to_vec();
    let (mut input, mut salt, mut nonce) = ([0u8; INPUT], [0u8; SALT], [0u8; NONCE]);
    input.copy_from_slice(take(INPUT)?);
    salt.copy_from_slice(take(SALT)?);
    nonce.copy_from_slice(take(NONCE)?);
    if bytes.len() < at + TAG {
        return Err(Refused::Shape);
    }
    Ok(Read { head: Head { credential, input }, fresh: Fresh { salt, nonce }, front: &bytes[..at], sealed: &bytes[at..] })
}

pub fn seal(product: &str, secret: &[u8; SECRET], head: &Head, fresh: &Fresh, body: &[u8]) -> Result<Vec<u8>, Refused> {
    if head.credential.is_empty() || head.credential.len() > CREDENTIAL_MAX {
        return Err(Refused::Shape);
    }
    let mut out = front(head, fresh);
    let mut key = key_of(product, secret, &fresh.salt).ok_or(Refused::Shape)?;
    let sealed = chacha20poly1305::XChaCha20Poly1305::new((&key).into()).encrypt((&fresh.nonce).into(), Payload { msg: body, aad: &out });
    key.zeroize();
    out.extend_from_slice(&sealed.map_err(|_| Refused::Shape)?);
    Ok(out)
}

pub fn head(bytes: &[u8]) -> Result<Head, Refused> {
    read(bytes).map(|r| r.head)
}

pub fn open(product: &str, secret: &[u8; SECRET], bytes: &[u8]) -> Result<Opened, Refused> {
    let r = read(bytes)?;
    let mut key = key_of(product, secret, &r.fresh.salt).ok_or(Refused::Shape)?;
    let opened = chacha20poly1305::XChaCha20Poly1305::new((&key).into()).decrypt((&r.fresh.nonce).into(), Payload { msg: r.sealed, aad: r.front });
    key.zeroize();
    opened.map(Opened).map_err(|_| Refused::Secret)
}
