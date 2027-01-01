pub use zikaron_vault::crypto::*;

pub fn fresh_secret() -> Result<[u8; 32], crate::Trouble> {
    loop {
        let mut b = [0u8; 32];
        crate::trouble::fill_random(&mut b)?;
        if public_of(&b).is_some() {
            return Ok(b);
        }
        zikaron_os::wipe(&mut b);
    }
}
