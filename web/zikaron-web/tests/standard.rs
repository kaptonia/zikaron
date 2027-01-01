mod common;

use common::*;

#[test]
fn with_the_products_own_key_derivation_a_page_and_its_backup_open() {
    assert_eq!(zikaron_vault::keybox::params(), zikaron_vault::kdf::BACKUP_FLOOR);
    let mut p = Page::fresh();
    p.made();
    let b = p.backed_up();
    let header = String::from_utf8_lossy(&b[..200]).into_owned();
    assert!(header.contains(r#""n":262144"#), "{header}");
    p.reload();
    p.start("null", false);
    p.open("unlock");
    p.act("Unlock", &format!(r#"{{"pin":"{PIN}"}}"#));
    assert_eq!(p.state("unlock"), "home");
}
