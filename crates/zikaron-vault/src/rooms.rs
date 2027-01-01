use crate::envelope::{Doc, GRANTS_HELD_DIR, KEPT_DIR, KITS_DIR, LABEL_FILE, LEDGER_DIR, SETTINGS_DIR, VERDICT_SUFFIX};
use zikaron_ledger::grantfile::TERMS_ROOM;

pub const FIRST_WINDOW_FILE: &str = "first-window.json";
pub const FLOWS_FILE: &str = "bridge-flows.json";
pub const LAST_AUDIT_FILE: &str = "last-audit.json";
pub const READ_ON_FILE: &str = "unfetched-read-on.json";
pub const RECORDS_DIR: &str = "records";
pub const RECORDS_FILE: &str = "index.json";
pub const LINKS_FILE: &str = "links.json";
pub const INDEX_DIR: &str = "backup";
pub const INDEX_FILE: &str = "index.json";

pub fn held_doc(rel: &str) -> Option<Doc> {
    if rel.starts_with(&format!("{}/", KEPT_DIR)) {
        return Some(Doc::KeptGrant);
    }
    if !rel.contains('/') && zikaron_layout::parse_entry_file(rel).is_some() {
        return Some(Doc::Held);
    }
    None
}

pub fn is_cache(name: &str) -> bool {
    name.ends_with(VERDICT_SUFFIX)
}

pub fn home_doc(rel: &str) -> Option<Doc> {
    let parts: Vec<&str> = rel.split('/').collect();
    let settings = SETTINGS_DIR;
    match parts.as_slice() {
        [s, f] if *s == settings && *f == crate::ground::SETTINGS_FILE => Some(Doc::Settings),
        [s, f] if *s == settings && *f == crate::queue::FILE => Some(Doc::Queue),
        [s, f] if *s == settings && *f == FIRST_WINDOW_FILE => Some(Doc::FirstWindow),
        [s, f] if *s == settings && *f == LAST_AUDIT_FILE => Some(Doc::LastAudit),
        [s, f] if *s == settings && *f == crate::unfetched::FILE => Some(Doc::Unfetched),
        [s, f] if *s == settings && *f == READ_ON_FILE => Some(Doc::Unfetched),
        [s, f] if *s == settings && *f == LABEL_FILE => Some(Doc::HomeLabel),
        [s, f] if *s == settings && *f == FLOWS_FILE => Some(Doc::Flows),
        [l, f] if *l == LEDGER_DIR && zikaron_layout::parse_entry_file(f).is_some() => Some(Doc::Entry),
        [g, f] if *g == GRANTS_HELD_DIR && is_cache(f) => Some(Doc::Verdict),
        [g, rest @ ..] if *g == GRANTS_HELD_DIR => held_doc(&rest.join("/")),
        [k, t, f] if *k == KITS_DIR && *t == TERMS_ROOM && f.starts_with("grant-") && f.ends_with(".json") => Some(Doc::TermsRecord),
        [k, t, d, _] if *k == KITS_DIR && *t == TERMS_ROOM && d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit()) => Some(Doc::TermsDoc),
        _ => None,
    }
}
