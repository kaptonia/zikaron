pub use zikaron_ledger::select::*;

pub fn read_ledger(root: &str) -> Result<Vec<Vec<u8>>, zikaron_store::codes::Trouble> {
    crate::seam_v2();
    let dir = zikaron_store::ledger::LedgerDir::open(root)?;
    Ok(dir.pile()?.items)
}
