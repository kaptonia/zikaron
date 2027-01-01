pub use zikaron_vault::readnets::*;

use crate::OfDisk;
use std::path::Path;

pub fn read(machine: &Path) -> Result<Vec<Row>, crate::Trouble> {
    let p = path_in(machine);
    let bytes = match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(crate::Trouble::io(&e, &p.display().to_string())),
    };
    parse(&bytes).map_err(|w| crate::Trouble::new(crate::Code::SettingsShape, format!("{}: {w}", p.display())))
}
