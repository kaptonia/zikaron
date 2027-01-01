use crate::onefile::{self, Caps, Shape};
use std::io::Read;

pub use crate::onefile::Bad;

pub const MAGIC: &str = match std::str::from_utf8(zikaron_kit::v2::tokens::ONE_FILE_MAGIC) {
    Ok(m) => m,
    Err(_) => panic!("the one-file head of kit law §4.1a is ASCII"),
};
pub const EXT: &str = "zkgrant";
pub const EXT_KIT: &str = "zkit";
pub const EXT_HAND: &str = "zkhand";
pub const MAX_TOTAL: u64 = 64 << 20;
pub const MAX_ITEMS: usize = 4096;

pub const SHAPE: Shape = Shape { magic: MAGIC, first: Some(crate::names::MANIFEST), name_ok: zikaron_kit::kitdir::is_kit_path };

pub fn encode(pairs: &[(String, Vec<u8>)]) -> Vec<u8> {
    crate::seam_v2();
    onefile::lay(SHAPE, pairs)
}

pub fn is_container(head: &[u8]) -> bool {
    head.starts_with(MAGIC.as_bytes())
}

pub fn decode_from(r: &mut impl Read) -> Result<Vec<(String, Vec<u8>)>, Bad> {
    crate::seam_v2();
    onefile::decode_from(r, SHAPE, Caps { total: Some(MAX_TOTAL), items: Some(MAX_ITEMS) })
}

pub fn decode(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, Bad> {
    decode_from(&mut &bytes[..])
}
