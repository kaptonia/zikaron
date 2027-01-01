use zikaron_webread::{Question, Reader, Table};

#[link(wasm_import_module = "host")]
unsafe extern "C" {
    fn random(at: *mut u8, len: usize) -> i32;
}

fn from_host(buf: &mut [u8]) -> Result<(), getrandom::Error> {
    // SAFETY: the pointer and the length are those of one buffer this call borrows alone, and the host writes no byte past them.
    if unsafe { random(buf.as_mut_ptr(), buf.len()) } == 0 { Ok(()) } else { Err(getrandom::Error::UNSUPPORTED) }
}

getrandom::register_custom_getrandom!(from_host);

// SAFETY: the name is this module's own and no other symbol of it is called so.
#[unsafe(no_mangle)]
pub extern "C" fn asks_at_once(now_ms: u64) -> usize {
    let table = Table { chain: 1, nodes: vec!["https://a.test".into(), "https://b.test".into()], ..Table::default() };
    Reader::new().action(None).ask(&table, Question::Head).tick(now_ms).ask.len()
}
